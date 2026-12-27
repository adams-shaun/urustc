# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.519424 | 3.020179 | 2.497481 | 0.002230 | 0.002396 | 0.002110 |
| any_completion_executor_select.test | RUN | 0.552753 | 3.051841 | 2.593504 | 0.002208 | 0.002414 | 0.001852 |
| any_completion_handler.test | RUN | 0.586284 | 2.787760 | 2.310815 | 0.001774 | 0.001924 | 0.001670 |
| any_completion_handler_select.test | RUN | 0.632033 | 2.907837 | 2.470740 | 0.001580 | 0.001956 | 0.001655 |
| any_io_executor.test | RUN | 0.587027 | 3.280485 | 2.674055 | 0.002252 | 0.002579 | 0.002214 |
| any_io_executor_select.test | RUN | 0.618815 | 3.254152 | 2.844085 | 0.002626 | 0.001964 | 0.002293 |
| append.test | RUN | 0.511465 | 2.659373 | 2.092901 | 0.001915 | 0.002016 | 0.001676 |
| append_select.test | RUN | 0.533972 | 2.731947 | 2.121053 | 0.001511 | 0.001842 | 0.001628 |
| as_tuple.test | RUN | 0.695364 | 3.281691 | 3.011970 | 0.001838 | 0.001637 | 0.001902 |
| as_tuple_select.test | RUN | 0.690323 | 3.216181 | 3.016059 | 0.001964 | 0.001797 | 0.001717 |
| associated_allocator.test | LINK | 0.149977 | 0.277492 | 0.315670 | — | — | — |
| associated_allocator_select.test | LINK | 0.149865 | 0.278621 | 0.302391 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.163920 | 0.309076 | 0.326393 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.164032 | 0.311737 | 0.327531 | — | — | — |
| associated_executor.test | LINK | 0.276387 | 0.538242 | 0.561697 | — | — | — |
| associated_executor_select.test | LINK | 0.266582 | 0.541042 | 0.555704 | — | — | — |
| associated_immediate_executor.test | LINK | 0.215113 | 0.460075 | 0.483483 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.221538 | 0.454960 | 0.535779 | — | — | — |
| associator.test | LINK | 0.125044 | 0.219700 | 0.264369 | — | — | — |
| associator_select.test | LINK | 0.128450 | 0.232537 | 0.257526 | — | — | — |
| awaitable.test | LINK | 0.126054 | 0.224284 | 0.265561 | — | — | — |
| awaitable_select.test | LINK | 0.123211 | 0.208330 | 0.270270 | — | — | — |
| basic_datagram_socket.test | LINK | 0.361692 | 0.699481 | 0.973866 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.374417 | 0.728947 | 0.999560 | — | — | — |
| basic_deadline_timer.test | LINK | 0.436233 | 0.862510 | 1.102185 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.442883 | 0.859448 | 1.120882 | — | — | — |
| basic_file.test | LINK | 0.122965 | 0.225048 | 0.255895 | — | — | — |
| basic_file_select.test | LINK | 0.125438 | 0.228944 | 0.259670 | — | — | — |
| basic_random_access_file.test | LINK | 0.122104 | 0.220072 | 0.264847 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.118670 | 0.220466 | 0.263663 | — | — | — |
| basic_raw_socket.test | LINK | 0.363983 | 0.715931 | 0.949807 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.365728 | 0.737115 | 0.976687 | — | — | — |
| basic_readable_pipe.test | LINK | 0.349691 | 0.697605 | 0.809451 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.363666 | 0.741634 | 0.996423 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.360624 | 0.710214 | 0.947286 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.358964 | 0.731325 | 0.960603 | — | — | — |
| basic_signal_set.test | LINK | 0.328177 | 0.655892 | 0.752615 | — | — | — |
| basic_signal_set_select.test | LINK | 0.346553 | 0.701240 | 0.908256 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.352591 | 0.697017 | 0.943761 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.361210 | 0.727703 | 0.955739 | — | — | — |
| basic_stream_file.test | LINK | 0.116943 | 0.225231 | 0.248964 | — | — | — |
| basic_stream_file_select.test | LINK | 0.118503 | 0.224636 | 0.254818 | — | — | — |
| basic_stream_socket.test | LINK | 0.346187 | 0.728028 | 0.918359 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.353249 | 0.738071 | 0.994713 | — | — | — |
| basic_streambuf.test | LINK | 0.175971 | 0.341301 | 0.375769 | — | — | — |
| basic_streambuf_select.test | LINK | 0.181210 | 0.330171 | 0.367774 | — | — | — |
| basic_waitable_timer.test | LINK | 0.335821 | 0.667504 | 0.889438 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.339063 | 0.690523 | 0.927274 | — | — | — |
| basic_writable_pipe.test | LINK | 0.339189 | 0.674860 | 0.836940 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.359025 | 0.728710 | 1.007860 | — | — | — |
| bind_allocator.test | RUN | 0.586141 | 2.752117 | 2.310339 | 0.002179 | 0.001896 | 0.002013 |
| bind_allocator_select.test | RUN | 0.606880 | 2.811173 | 2.299642 | 0.002071 | 0.002177 | 0.001899 |
| bind_cancellation_slot.test | RUN | 0.604224 | 2.801781 | 2.383850 | 0.001204 | 0.001572 | 0.001263 |
| bind_cancellation_slot_select.test | RUN | 0.626994 | 2.800906 | 2.238344 | 0.001466 | 0.001447 | 0.001252 |
| bind_executor.test | RUN | 0.448065 | 1.924868 | 1.443819 | 0.002321 | 0.002135 | 0.001872 |
| bind_executor_select.test | RUN | 0.396721 | 1.982164 | 1.418128 | 0.001942 | 0.002784 | 0.001678 |
| bind_immediate_executor.test | RUN | 0.295425 | 1.527713 | 0.868103 | 0.001386 | 0.001405 | 0.001150 |
| bind_immediate_executor_select.test | RUN | 0.303353 | 1.497712 | 0.981293 | 0.001409 | 0.001226 | 0.001172 |
| buffer.test | RUN | 0.188167 | 0.623313 | 0.524381 | 0.001384 | 0.001297 | 0.001116 |
| buffer_select.test | RUN | 0.191034 | 0.610361 | 0.536527 | 0.001385 | 0.001168 | 0.001154 |
| buffer_registration.test | LINK | 0.149793 | 0.321311 | 0.322903 | — | — | — |
| buffer_registration_select.test | LINK | 0.152665 | 0.325883 | 0.325003 | — | — | — |
| buffered_read_stream.test | RUN | 0.647366 | 4.123542 | 2.970936 | 0.001756 | 0.002212 | 0.002236 |
| buffered_read_stream_select.test | RUN | 0.671753 | 4.213777 | 3.074167 | 0.001832 | 0.002316 | 0.002002 |
| buffered_stream.test | RUN | 0.873193 | 6.880222 | 5.936956 | 0.002178 | 0.002328 | 0.002004 |
| buffered_stream_select.test | RUN | 0.938780 | 6.853577 | 5.685397 | 0.002200 | 0.002296 | 0.002162 |
| buffered_write_stream.test | RUN | 1.067701 | 5.748485 | 5.026261 | 0.002282 | 0.002434 | 0.002007 |
| buffered_write_stream_select.test | RUN | 1.107012 | 5.839872 | 4.818261 | 0.002218 | 0.002236 | 0.001811 |
| buffers_iterator.test | RUN | 0.268562 | 0.506505 | 0.751652 | 0.001753 | 0.001720 | 0.001437 |
| buffers_iterator_select.test | RUN | 0.271404 | 0.494409 | 0.760877 | 0.001703 | 0.001727 | 0.001588 |
| cancel_after.test | RUN | 0.824159 | 4.398657 | 3.543973 | 0.004066 | 0.004293 | 0.002117 |
| cancel_after_select.test | RUN | 0.818892 | 4.384869 | 3.528799 | 0.003994 | 0.004426 | 0.002370 |
| cancel_at.test | RUN | 0.748937 | 4.142137 | 3.527778 | 0.003937 | 0.003778 | 0.002306 |
| cancel_at_select.test | RUN | 0.743891 | 4.131510 | 3.499858 | 0.003386 | 0.003210 | 0.001988 |
| cancellation_signal.test | LINK | 0.110424 | 0.204840 | 0.234899 | — | — | — |
| cancellation_signal_select.test | LINK | 0.120550 | 0.200199 | 0.225661 | — | — | — |
| cancellation_state.test | LINK | 0.114604 | 0.200042 | 0.327524 | — | — | — |
| cancellation_state_select.test | LINK | 0.139263 | 0.204375 | 0.327392 | — | — | — |
| cancellation_type.test | LINK | 0.120610 | 0.173897 | 0.249307 | — | — | — |
| cancellation_type_select.test | LINK | 0.119218 | 0.229265 | 0.255592 | — | — | — |
| co_composed.test | RUN | 0.120885 | 0.226610 | 0.256923 | 0.001603 | 0.001632 | 0.001406 |
| co_composed_select.test | RUN | 0.125778 | 0.241043 | 0.263169 | 0.001602 | 0.001622 | 0.001510 |
| co_spawn.test | LINK | 0.120641 | 0.240507 | 0.248924 | — | — | — |
| co_spawn_select.test | LINK | 0.120043 | 0.234968 | 0.262581 | — | — | — |
| completion_condition.test | LINK | 0.155805 | 0.355766 | 0.356652 | — | — | — |
| completion_condition_select.test | LINK | 0.155305 | 0.365542 | 0.348355 | — | — | — |
| compose.test | RUN | 0.691715 | 3.512385 | 2.933448 | 0.002377 | 0.002301 | 0.001948 |
| compose_select.test | RUN | 0.699786 | 3.463212 | 2.898472 | 0.001867 | 0.002305 | 0.002004 |
| composed.test | RUN | 0.699801 | 3.427358 | 2.825752 | 0.001906 | 0.001911 | 0.001465 |
| composed_select.test | RUN | 0.695948 | 3.372965 | 2.767327 | 0.001858 | 0.002010 | 0.001725 |
| config.test | RUN | 0.371434 | 2.142327 | 1.205673 | 0.002233 | 0.001826 | 0.001613 |
| config_select.test | RUN | 0.377700 | 2.291491 | 1.385190 | 0.001560 | 0.001623 | 0.001543 |
| connect.test | LINK | 1.123473 | 7.378861 | 6.197742 | — | — | — |
| connect_select.test | LINK | 1.130610 | 7.412889 | 6.167621 | — | — | — |
| connect_pipe.test | RUN | 0.597284 | 2.785296 | 2.233452 | 0.001776 | 0.001905 | 0.001870 |
| connect_pipe_select.test | RUN | 0.625722 | 2.907525 | 2.391798 | 0.001610 | 0.001782 | 0.001790 |
| consign.test | RUN | 0.506962 | 2.735144 | 2.108804 | 0.001755 | 0.001654 | 0.001688 |
| consign_select.test | RUN | 0.513381 | 2.777339 | 2.040532 | 0.001440 | 0.001952 | 0.001613 |
| coroutine.test | LINK | 0.120066 | 0.287898 | 0.303838 | — | — | — |
| coroutine_select.test | LINK | 0.119196 | 0.267519 | 0.294613 | — | — | — |
| deadline_timer.test | RUN | 0.722814 | 3.542948 | 3.050702 | 0.003122 | 0.003338 | 0.003178 |
| deadline_timer_select.test | RUN | 0.728776 | 3.507945 | 3.043153 | 0.002748 | 0.002764 | 0.002525 |
| deferred.test | RUN | 0.129449 | 0.251685 | 0.270010 | 0.001570 | 0.001806 | 0.001620 |
| deferred_select.test | RUN | 0.129892 | 0.251347 | 0.268324 | 0.001373 | 0.001821 | 0.001509 |
| detached.test | LINK | 0.143884 | 0.279818 | 0.302374 | — | — | — |
| detached_select.test | LINK | 0.147368 | 0.286717 | 0.304525 | — | — | — |
| disposition.test | RUN | 0.132879 | 0.664565 | 0.564093 | 0.001378 | 0.001927 | 0.001598 |
| disposition_select.test | RUN | 0.134697 | 0.667009 | 0.564039 | 0.001213 | 0.001786 | 0.001754 |
| error.test | RUN | 0.123616 | 0.643023 | 0.508400 | 0.001288 | 0.001851 | 0.001722 |
| error_select.test | RUN | 0.122695 | 0.654427 | 0.518323 | 0.001187 | 0.001830 | 0.001682 |
| file_base.test | LINK | 0.153471 | 0.539904 | 0.580910 | — | — | — |
| file_base_select.test | LINK | 0.154434 | 0.525489 | 0.532937 | — | — | — |
| fwd_first.test | LINK | 0.349859 | 0.808771 | 1.040873 | — | — | — |
| fwd_last.test | LINK | 0.355159 | 0.765157 | 1.015028 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.134592 | 0.313418 | 0.358958 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.136790 | 0.320763 | 0.348462 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.518966 | 2.810535 | 2.034393 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.517556 | 2.863792 | 1.966959 | — | — | — |
| generic_raw_protocol.test | LINK | 0.518302 | 2.792591 | 2.041145 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.509425 | 2.835823 | 1.982110 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.479384 | 2.366684 | 1.741020 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.468320 | 2.424765 | 1.705759 | — | — | — |
| generic_stream_protocol.test | LINK | 0.578283 | 2.554820 | 1.892243 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.574387 | 2.615216 | 1.884212 | — | — | — |
| high_resolution_timer.test | LINK | 0.219420 | 0.468915 | 0.561404 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.222314 | 0.459095 | 0.579273 | — | — | — |
| immediate.test | LINK | 0.154821 | 0.348865 | 0.346505 | — | — | — |
| immediate_select.test | LINK | 0.154362 | 0.346802 | 0.340194 | — | — | — |
| inline_executor.test | RUN | 0.186276 | 0.544761 | 0.524337 | 0.001214 | 0.001394 | 0.001289 |
| inline_executor_select.test | RUN | 0.182273 | 0.545499 | 0.524975 | 0.001410 | 0.001400 | 0.001135 |
| inline_or_executor.test | RUN | 0.317948 | 1.637465 | 1.002933 | 0.001420 | 0.001446 | 0.001204 |
| inline_or_executor_select.test | RUN | 0.322082 | 1.637670 | 1.088318 | 0.001191 | 0.001305 | 0.001235 |
| io_context.test | RUN | 0.443422 | 2.480133 | 1.780267 | 0.002184 | 0.002371 | 0.002220 |
| io_context_select.test | RUN | 0.446514 | 2.461611 | 1.814445 | 0.002192 | 0.002188 | 0.001891 |
| io_context_strand.test | RUN | 0.404631 | 2.137549 | 1.541349 | 0.002049 | 0.002229 | 0.001896 |
| io_context_strand_select.test | RUN | 0.406443 | 2.126400 | 1.499831 | 0.002067 | 0.002276 | 0.001635 |
| ip_address.test | LINK | 0.155537 | 0.552359 | 0.436296 | — | — | — |
| ip_address_select.test | LINK | 0.155577 | 0.536243 | 0.438313 | — | — | — |
| ip_address_v4.test | LINK | 0.159592 | 0.533229 | 0.472990 | — | — | — |
| ip_address_v4_select.test | LINK | 0.159753 | 0.533288 | 0.466036 | — | — | — |
| ip_address_v6.test | LINK | 0.194599 | 0.701984 | 0.563882 | — | — | — |
| ip_address_v6_select.test | LINK | 0.194834 | 0.706786 | 0.560036 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.140374 | 0.359123 | 0.459311 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.139487 | 0.488089 | 0.520093 | — | — | — |
| ip_basic_resolver.test | LINK | 0.230414 | 0.707971 | 0.895113 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.237954 | 0.719933 | 0.935284 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.080706 | 0.232683 | 0.257576 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.079539 | 0.225774 | 0.260486 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.143359 | 0.493266 | 0.597323 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.141785 | 0.494600 | 0.587597 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.132851 | 0.459924 | 0.561978 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.132713 | 0.440865 | 0.568124 | — | — | — |
| ip_host_name.test | RUN | 0.146675 | 0.605934 | 0.640984 | 0.001189 | 0.001793 | 0.001342 |
| ip_host_name_select.test | RUN | 0.144326 | 0.605622 | 0.634515 | 0.001260 | 0.001564 | 0.001362 |
| ip_icmp.test | RUN | 0.629993 | 5.888657 | 4.215945 | 0.001384 | 0.001842 | 0.001322 |
| ip_icmp_select.test | RUN | 0.638172 | 5.981824 | 4.113140 | 0.001249 | 0.001778 | 0.001529 |
| ip_multicast.test | RUN | 0.388858 | 2.968615 | 2.286728 | 0.001450 | 0.001752 | 0.001638 |
| ip_multicast_select.test | RUN | 0.395579 | 2.943018 | 2.289973 | 0.001295 | 0.001647 | 0.001703 |
| ip_resolver_query_base.test | LINK | 0.094751 | 0.252422 | 0.280571 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.094107 | 0.254619 | 0.278295 | — | — | — |
| ip_tcp.test | RUN | 0.933253 | 8.523293 | 6.539678 | 0.001884 | 0.002776 | 0.002284 |
| ip_tcp_select.test | RUN | 0.939934 | 8.938314 | 6.385095 | 0.001512 | 0.002565 | 0.002209 |
| ip_udp.test | RUN | 0.677412 | 6.166471 | 4.462695 | 0.001530 | 0.002094 | 0.001708 |
| ip_udp_select.test | RUN | 0.672461 | 6.296170 | 4.285762 | 0.001402 | 0.001938 | 0.001814 |
| ip_unicast.test | RUN | 0.369145 | 2.677762 | 2.037312 | 0.001498 | 0.001946 | 0.001504 |
| ip_unicast_select.test | RUN | 0.371414 | 2.705789 | 2.024462 | 0.001503 | 0.001916 | 0.001558 |
| ip_v6_only.test | RUN | 0.354328 | 2.754276 | 2.099504 | 0.001371 | 0.002072 | 0.001526 |
| ip_v6_only_select.test | RUN | 0.356134 | 2.856527 | 2.023791 | 0.001375 | 0.001854 | 0.001442 |
| is_read_buffered.test | RUN | 0.253631 | 0.842093 | 1.089951 | 0.001265 | 0.001651 | 0.001340 |
| is_read_buffered_select.test | RUN | 0.257282 | 0.848187 | 1.126977 | 0.000948 | 0.001762 | 0.001460 |
| is_write_buffered.test | RUN | 0.252641 | 0.841212 | 1.068131 | 0.001313 | 0.001748 | 0.001466 |
| is_write_buffered_select.test | RUN | 0.254411 | 0.847224 | 1.091747 | 0.001246 | 0.001708 | 0.001471 |
| local_basic_endpoint.test | LINK | 0.141612 | 0.473611 | 0.562872 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.141975 | 0.456928 | 0.556294 | — | — | — |
| local_connect_pair.test | LINK | 0.329963 | 2.662852 | 1.912617 | — | — | — |
| local_connect_pair_select.test | LINK | 0.333766 | 2.633270 | 1.892858 | — | — | — |
| local_datagram_protocol.test | LINK | 0.436463 | 3.540683 | 2.749038 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.437006 | 3.563341 | 2.657834 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.454818 | 3.489497 | 2.692898 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.452269 | 3.513723 | 2.687675 | — | — | — |
| local_stream_protocol.test | LINK | 0.424132 | 3.325263 | 2.585268 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.429082 | 3.344746 | 2.564880 | — | — | — |
| placeholders.test | LINK | 0.094729 | 0.250037 | 0.286428 | — | — | — |
| placeholders_select.test | LINK | 0.095050 | 0.248676 | 0.291112 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.223660 | 0.703023 | 0.798837 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.231588 | 0.764809 | 0.955837 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.245388 | 0.705787 | 0.801756 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.250410 | 0.743021 | 0.974368 | — | — | — |
| posix_descriptor_base.test | LINK | 0.099309 | 0.275862 | 0.257543 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.101340 | 0.275213 | 0.254921 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.453552 | 3.371091 | 2.516042 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.444359 | 3.456229 | 2.565475 | — | — | — |
| prepend.test | RUN | 0.527421 | 2.717184 | 2.003878 | 0.001458 | 0.001954 | 0.001494 |
| prepend_select.test | RUN | 0.541430 | 2.769724 | 1.972830 | 0.001384 | 0.001936 | 0.001356 |
| random_access_file.test | LINK | 0.312649 | 0.639769 | 0.646450 | — | — | — |
| random_access_file_select.test | LINK | 0.319134 | 0.685411 | 0.823692 | — | — | — |
| read.test | RUN | 2.161650 | 17.743094 | 11.349921 | 0.002302 | 0.002098 | 0.002214 |
| read_select.test | RUN | 2.173899 | 17.655593 | 11.430746 | 0.002052 | 0.002265 | 0.002148 |
| read_at.test | RUN | 2.110780 | 26.446759 | 15.524626 | 0.002571 | 0.002865 | 0.002256 |
| read_at_select.test | RUN | 2.141173 | 26.102672 | 15.622626 | 0.002408 | 0.002789 | 0.002208 |
| read_until.test | RUN | 1.005240 | 6.374934 | 4.206213 | 0.001409 | 0.002114 | 0.001628 |
| read_until_select.test | RUN | 1.011461 | 6.359006 | 4.349615 | 0.001508 | 0.001994 | 0.001712 |
| readable_pipe.test | LINK | 0.530462 | 2.690080 | 1.971058 | — | — | — |
| readable_pipe_select.test | LINK | 0.550774 | 2.819445 | 2.072064 | — | — | — |
| recycling_allocator.test | RUN | 0.174799 | 0.396468 | 0.392045 | 0.001804 | 0.001421 | 0.001502 |
| recycling_allocator_select.test | RUN | 0.177666 | 0.404559 | 0.389598 | 0.001772 | 0.001607 | 0.001487 |
| redirect_disposition.test | LINK | 0.696150 | 3.821936 | 3.023929 | — | — | — |
| redirect_disposition_select.test | LINK | 0.707682 | 3.788202 | 3.016303 | — | — | — |
| redirect_error.test | LINK | 0.647358 | 3.181003 | 2.630612 | — | — | — |
| redirect_error_select.test | LINK | 0.658904 | 3.180903 | 2.632533 | — | — | — |
| registered_buffer.test | LINK | 0.161554 | 0.321613 | 0.369880 | — | — | — |
| registered_buffer_select.test | LINK | 0.162065 | 0.318918 | 0.370725 | — | — | — |
| signal_set.test | RUN | 0.500724 | 2.670168 | 1.846728 | 0.001598 | 0.001664 | 0.001479 |
| signal_set_select.test | RUN | 0.521029 | 2.770547 | 2.022679 | 0.001469 | 0.001878 | 0.001498 |
| signal_set_base.test | LINK | 0.136621 | 0.251097 | 0.242787 | — | — | — |
| signal_set_base_select.test | LINK | 0.140087 | 0.255037 | 0.244075 | — | — | — |
| socket_base.test | RUN | 0.633331 | 4.245938 | 2.719153 | 0.002002 | 0.002019 | 0.001674 |
| socket_base_select.test | RUN | 0.646024 | 4.067773 | 2.702102 | 0.001894 | 0.001976 | 0.001609 |
| spawn.test | RUN | 1.060668 | 6.494444 | 4.871587 | 0.001787 | 0.002008 | 0.001854 |
| spawn_select.test | RUN | 1.068193 | 6.459416 | 4.873517 | 0.001708 | 0.001972 | 0.001770 |
| static_thread_pool.test | RUN | 0.301165 | 0.631967 | 0.632545 | 0.001652 | 0.001680 | 0.001506 |
| static_thread_pool_select.test | RUN | 0.315971 | 0.664456 | 0.824722 | 0.001624 | 0.001678 | 0.001533 |
| steady_timer.test | LINK | 0.337074 | 0.670452 | 0.862823 | — | — | — |
| steady_timer_select.test | LINK | 0.341032 | 0.701990 | 0.898668 | — | — | — |
| strand.test | RUN | 0.687393 | 3.653928 | 2.902548 | 0.002600 | 0.002406 | 0.002235 |
| strand_select.test | RUN | 0.686538 | 3.641704 | 2.906057 | 0.002411 | 0.002217 | 0.002311 |
| stream_file.test | LINK | 0.333739 | 0.633009 | 0.634997 | — | — | — |
| stream_file_select.test | LINK | 0.343366 | 0.684951 | 0.816510 | — | — | — |
| streambuf.test | RUN | 0.131823 | 0.362673 | 0.451483 | 0.001350 | 0.001430 | 0.001566 |
| streambuf_select.test | RUN | 0.131000 | 0.358637 | 0.349320 | 0.001307 | 0.001376 | 0.001120 |
| system_timer.test | LINK | 0.435449 | 2.437192 | 1.790407 | — | — | — |
| system_timer_select.test | LINK | 0.444176 | 2.354811 | 1.649059 | — | — | — |
| system_context.test | LINK | 0.200653 | 0.420819 | 0.390896 | — | — | — |
| system_context_select.test | LINK | 0.211742 | 0.441387 | 0.493796 | — | — | — |
| system_executor.test | LINK | 0.263682 | 1.353749 | 0.792002 | — | — | — |
| system_executor_select.test | LINK | 0.279083 | 1.302830 | 0.873468 | — | — | — |
| this_coro.test | LINK | 0.084175 | 0.155793 | 0.156418 | — | — | — |
| this_coro_select.test | LINK | 0.082854 | 0.152738 | 0.159660 | — | — | — |
| thread_pool.test | RUN | 0.301184 | 1.784154 | 1.020362 | 0.002370 | 0.002448 | 0.002094 |
| thread_pool_select.test | RUN | 0.310628 | 1.776428 | 1.100043 | 0.002319 | 0.002529 | 0.002064 |
| time_traits.test | LINK | 0.176323 | 0.324780 | 0.319897 | — | — | — |
| time_traits_select.test | LINK | 0.173818 | 0.322694 | 0.319754 | — | — | — |
| ts_buffer.test | LINK | 0.169123 | 0.440803 | 0.338761 | — | — | — |
| ts_buffer_select.test | LINK | 0.168657 | 0.443379 | 0.335884 | — | — | — |
| ts_executor.test | LINK | 0.246280 | 0.752201 | 0.531475 | — | — | — |
| ts_executor_select.test | LINK | 0.255658 | 0.794577 | 0.640573 | — | — | — |
| ts_internet.test | LINK | 0.256798 | 0.824340 | 0.651273 | — | — | — |
| ts_internet_select.test | LINK | 0.267466 | 0.847839 | 0.660117 | — | — | — |
| ts_io_context.test | LINK | 0.206951 | 0.665604 | 0.397956 | — | — | — |
| ts_io_context_select.test | LINK | 0.216245 | 0.709365 | 0.526692 | — | — | — |
| ts_net.test | LINK | 0.301430 | 1.017835 | 1.073474 | — | — | — |
| ts_net_select.test | LINK | 0.312019 | 1.016714 | 1.306168 | — | — | — |
| ts_netfwd.test | LINK | 0.308177 | 0.975581 | 1.134816 | — | — | — |
| ts_netfwd_select.test | LINK | 0.315172 | 1.008507 | 1.331321 | — | — | — |
| ts_socket.test | LINK | 0.254270 | 0.776240 | 0.985249 | — | — | — |
| ts_socket_select.test | LINK | 0.260224 | 0.794531 | 1.000687 | — | — | — |
| ts_timer.test | LINK | 0.224486 | 0.704555 | 0.860750 | — | — | — |
| ts_timer_select.test | LINK | 0.225971 | 0.720101 | 0.883234 | — | — | — |
| use_awaitable.test | LINK | 0.080447 | 0.236655 | 0.248398 | — | — | — |
| use_awaitable_select.test | LINK | 0.082117 | 0.235066 | 0.249803 | — | — | — |
| wait_traits.test | LINK | 0.093055 | 0.228002 | 0.247631 | — | — | — |
| wait_traits_select.test | LINK | 0.087923 | 0.228357 | 0.254622 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.082607 | 0.231294 | 0.249834 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.085402 | 0.231173 | 0.251110 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.083578 | 0.233301 | 0.255059 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.088088 | 0.229598 | 0.256650 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.082804 | 0.250040 | 0.244133 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.082789 | 0.254435 | 0.246440 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.083065 | 0.231479 | 0.243688 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.084845 | 0.226132 | 0.243121 | — | — | — |
| windows_object_handle.test | LINK | 0.219000 | 0.626980 | 0.657736 | — | — | — |
| windows_object_handle_select.test | LINK | 0.228024 | 0.660516 | 0.794678 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.226600 | 0.665355 | 0.703592 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.239894 | 0.709537 | 0.870674 | — | — | — |
| windows_random_access_handle.test | LINK | 0.268740 | 0.637359 | 0.646673 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.224504 | 0.680606 | 0.825202 | — | — | — |
| windows_stream_handle.test | LINK | 0.261215 | 0.624388 | 0.643325 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.329861 | 0.673106 | 0.814434 | — | — | — |
| writable_pipe.test | LINK | 0.534546 | 2.690890 | 2.074347 | — | — | — |
| writable_pipe_select.test | LINK | 0.561150 | 2.813924 | 2.141060 | — | — | — |
| write.test | RUN | 2.164731 | 14.442547 | 11.390557 | 0.002557 | 0.002029 | 0.002006 |
| write_select.test | RUN | 2.178656 | 14.448854 | 11.512426 | 0.002497 | 0.002287 | 0.002052 |
| write_at.test | RUN | 2.084567 | 21.680034 | 14.543999 | 0.002572 | 0.002536 | 0.002204 |
| write_at_select.test | RUN | 2.100496 | 21.590297 | 14.661484 | 0.002442 | 0.002693 | 0.002233 |
| any_executor.test | RUN | 0.728911 | 7.331948 | 4.474917 | 0.002236 | 0.002300 | 0.002180 |
| blocking.test | RUN | 1.411697 | 8.127161 | 9.204679 | 0.006321 | 0.006014 | 0.006012 |
| blocking_adaptation.test | RUN | 0.719856 | 3.420715 | 4.145124 | 0.002961 | 0.003769 | 0.003369 |
| context_as.test | RUN | 0.426193 | 2.406742 | 1.452867 | 0.001886 | 0.001980 | 0.001578 |
| executor.test | RUN | 0.123647 | 0.231122 | 0.259403 | 0.002238 | 0.001864 | 0.001474 |
| inline_exception_handling.test | RUN | 1.371219 | 7.386898 | 9.303050 | 0.004543 | 0.004736 | 0.004154 |
| invocable_archetype.test | RUN | 0.128972 | 0.239421 | 0.260833 | 0.001800 | 0.001858 | 0.001427 |
| mapping.test | RUN | 1.378763 | 7.151615 | 8.632674 | 0.004699 | 0.004937 | 0.004285 |
| outstanding_work.test | RUN | 0.635214 | 3.146466 | 3.978452 | 0.003761 | 0.003733 | 0.003508 |
| prefer_only.test | RUN | 0.232130 | 1.253445 | 0.885638 | 0.001909 | 0.001684 | 0.001540 |
| relationship.test | RUN | 0.533884 | 3.168392 | 4.087206 | 0.002649 | 0.003770 | 0.003216 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.976×, 1.005× | 1.027× |
| clang | 0.996×† | 0.954×, 1.037× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001382s | 0.001363s | 0.001386s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001325s | 0.001347s | 0.001338s | byte equality observed |
| any_completion_handler.test | 10 | 0.001051s | 0.001066s | 0.001048s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001052s | 0.001070s | 0.001037s | byte equality observed |
| any_io_executor.test | 7 | 0.001322s | 0.001312s | 0.001318s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001292s | 0.001282s | 0.001278s | byte equality observed |
| append.test | 8 | 0.000992s | 0.001024s | 0.001021s | byte equality observed |
| append_select.test | 9 | 0.001004s | 0.000990s | 0.000999s | byte equality observed |
| as_tuple.test | 8 | 0.001066s | 0.001087s | 0.001051s | byte equality observed |
| as_tuple_select.test | 10 | 0.000973s | 0.001027s | 0.001007s | byte equality observed |
| bind_allocator.test | 1 | 0.001485s | 0.001358s | 0.001392s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001122s | 0.001168s | 0.001162s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000946s | 0.000964s | 0.000925s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000881s | 0.000900s | 0.000880s | byte equality observed |
| bind_executor.test | 1 | 0.001365s | 0.001337s | 0.001343s | byte equality observed |
| bind_executor_select.test | 1 | 0.001316s | 0.001514s | 0.001338s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000917s | 0.000910s | 0.000893s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000898s | 0.000921s | 0.000885s | byte equality observed |
| buffer.test | 10 | 0.000875s | 0.000914s | 0.000857s | byte equality observed |
| buffer_select.test | 10 | 0.000873s | 0.000872s | 0.000847s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001148s | 0.001135s | 0.001134s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001100s | 0.001083s | 0.001089s | byte equality observed |
| buffered_stream.test | 10 | 0.001104s | 0.001137s | 0.001107s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001096s | 0.001106s | 0.001102s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001134s | 0.001139s | 0.001123s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001113s | 0.001112s | 0.001124s | byte equality observed |
| buffers_iterator.test | 10 | 0.000866s | 0.000842s | 0.000842s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000828s | 0.000821s | 0.000849s | byte equality observed |
| cancel_after.test | 1 | 0.002447s | 0.002165s | 0.002253s | byte equality observed |
| cancel_after_select.test | 1 | 0.001989s | 0.001929s | 0.001906s | byte equality observed |
| cancel_at.test | 1 | 0.002450s | 0.002550s | 0.002432s | byte equality observed |
| cancel_at_select.test | 1 | 0.002086s | 0.002448s | 0.002246s | byte equality observed |
| co_composed.test | 5 | 0.000900s | 0.000903s | 0.000888s | byte equality observed |
| co_composed_select.test | 9 | 0.000817s | 0.000820s | 0.000818s | byte equality observed |
| compose.test | 1 | 0.001308s | 0.001271s | 0.001220s | byte equality observed |
| compose_select.test | 1 | 0.001119s | 0.001073s | 0.001058s | byte equality observed |
| composed.test | 1 | 0.001615s | 0.001618s | 0.001538s | byte equality observed |
| composed_select.test | 1 | 0.001128s | 0.001138s | 0.001092s | byte equality observed |
| config.test | 10 | 0.000929s | 0.000908s | 0.000892s | byte equality observed |
| config_select.test | 10 | 0.000934s | 0.000884s | 0.000909s | byte equality observed |
| connect_pipe.test | 10 | 0.000958s | 0.000932s | 0.000933s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000924s | 0.000914s | 0.000903s | byte equality observed |
| consign.test | 10 | 0.000911s | 0.000937s | 0.000943s | byte equality observed |
| consign_select.test | 10 | 0.000885s | 0.000881s | 0.000866s | byte equality observed |
| deadline_timer.test | 1 | 0.001972s | 0.001958s | 0.002004s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001741s | 0.001756s | 0.001795s | byte equality observed |
| deferred.test | 10 | 0.000865s | 0.000831s | 0.000856s | byte equality observed |
| deferred_select.test | 10 | 0.000817s | 0.000778s | 0.000822s | byte equality observed |
| disposition.test | 10 | 0.000861s | 0.000832s | 0.000854s | byte equality observed |
| disposition_select.test | 10 | 0.000857s | 0.000833s | 0.000845s | byte equality observed |
| error.test | 10 | 0.000831s | 0.000817s | 0.000790s | byte equality observed |
| error_select.test | 10 | 0.000828s | 0.000823s | 0.000792s | byte equality observed |
| inline_executor.test | 10 | 0.000844s | 0.000851s | 0.000801s | byte equality observed |
| inline_executor_select.test | 10 | 0.000842s | 0.000848s | 0.000811s | byte equality observed |
| inline_or_executor.test | 10 | 0.000851s | 0.000853s | 0.000825s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000854s | 0.000855s | 0.000823s | byte equality observed |
| io_context.test | 1 | 0.001615s | 0.001630s | 0.001592s | byte equality observed |
| io_context_select.test | 1 | 0.001508s | 0.001835s | 0.001612s | byte equality observed |
| io_context_strand.test | 1 | 0.001966s | 0.001906s | 0.001946s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001693s | 0.001498s | 0.001413s | byte equality observed |
| ip_host_name.test | 10 | 0.000869s | 0.000887s | 0.000879s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000821s | 0.000826s | 0.000844s | byte equality observed |
| ip_icmp.test | 10 | 0.000855s | 0.000852s | 0.000867s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000849s | 0.000853s | 0.000864s | byte equality observed |
| ip_multicast.test | 10 | 0.000920s | 0.000910s | 0.000914s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000897s | 0.000889s | 0.000886s | byte equality observed |
| ip_tcp.test | 10 | 0.001254s | 0.001269s | 0.001282s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001190s | 0.001212s | 0.001203s | byte equality observed |
| ip_udp.test | 10 | 0.000919s | 0.000934s | 0.000925s | byte equality observed |
| ip_udp_select.test | 10 | 0.000908s | 0.000922s | 0.000919s | byte equality observed |
| ip_unicast.test | 10 | 0.000897s | 0.000885s | 0.000886s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000872s | 0.000874s | 0.000878s | byte equality observed |
| ip_v6_only.test | 10 | 0.000901s | 0.000880s | 0.000903s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000902s | 0.000875s | 0.000905s | byte equality observed |
| is_read_buffered.test | 10 | 0.000847s | 0.000803s | 0.000828s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000842s | 0.000809s | 0.000822s | byte equality observed |
| is_write_buffered.test | 10 | 0.000859s | 0.000831s | 0.000823s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000854s | 0.000840s | 0.000821s | byte equality observed |
| prepend.test | 10 | 0.000910s | 0.000933s | 0.000880s | byte equality observed |
| prepend_select.test | 10 | 0.000894s | 0.000897s | 0.000893s | byte equality observed |
| read.test | 10 | 0.001276s | 0.001223s | 0.001234s | byte equality observed |
| read_at.test | 10 | 0.001454s | 0.001464s | 0.001319s | byte equality observed |
| read_at_select.test | 10 | 0.001411s | 0.001489s | 0.001358s | byte equality observed |
| read_select.test | 10 | 0.001261s | 0.001203s | 0.001228s | byte equality observed |
| read_until.test | 10 | 0.001028s | 0.001028s | 0.001000s | byte equality observed |
| read_until_select.test | 10 | 0.001032s | 0.000999s | 0.001014s | byte equality observed |
| recycling_allocator.test | 10 | 0.000837s | 0.000854s | 0.000849s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000854s | 0.000867s | 0.000862s | byte equality observed |
| signal_set.test | 10 | 0.000879s | 0.000897s | 0.000863s | byte equality observed |
| signal_set_select.test | 10 | 0.000865s | 0.000878s | 0.000861s | byte equality observed |
| socket_base.test | 10 | 0.000972s | 0.000979s | 0.000952s | byte equality observed |
| socket_base_select.test | 10 | 0.000964s | 0.000959s | 0.000973s | byte equality observed |
| spawn.test | 10 | 0.001047s | 0.001040s | 0.001031s | byte equality observed |
| spawn_select.test | 10 | 0.001036s | 0.001068s | 0.001064s | byte equality observed |
| static_thread_pool.test | 10 | 0.000841s | 0.000856s | 0.000854s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000830s | 0.000834s | 0.000810s | byte equality observed |
| strand.test | 1 | 0.001563s | 0.001603s | 0.001622s | byte equality observed |
| strand_select.test | 1 | 0.001309s | 0.001329s | 0.001361s | byte equality observed |
| streambuf.test | 10 | 0.000887s | 0.000907s | 0.000902s | byte equality observed |
| streambuf_select.test | 10 | 0.000861s | 0.000869s | 0.000871s | byte equality observed |
| thread_pool.test | 10 | 0.001812s | 0.001818s | 0.001828s | byte equality observed |
| thread_pool_select.test | 10 | 0.001776s | 0.001809s | 0.001854s | byte equality observed |
| write.test | 10 | 0.001296s | 0.001273s | 0.001291s | byte equality observed |
| write_at.test | 10 | 0.001355s | 0.001377s | 0.001312s | byte equality observed |
| write_at_select.test | 10 | 0.001337s | 0.001349s | 0.001322s | byte equality observed |
| write_select.test | 10 | 0.001276s | 0.001242s | 0.001227s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
