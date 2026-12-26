# Public benchmarks: Intel (GitHub)

Measured compiler: [`bba775538`](https://github.com/urustc/urustc/commit/bba7755388487c5b67c5098b65f56a3eace2b669) · [CI run](https://github.com/urustc/urustc/actions/runs/52006526969) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.25× | 79 | 2.81× | 79 |
| Compile CPU, `-O0` | 3.10× | 79 | 3.05× | 79 |
| Compile CPU, `-O3` | 4.23× | 81 | 3.68× | 81 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.04× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.12× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.15× | 81 | 1.07× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.927 to 1.017; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.72× |
| bg/nbody/2 | 0.82× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.091 | 0.335 | 3.68× | 0.231 | 2.54× | ok |
| Adobe-C++/loop_unroll | 0.070 | 0.734 | 10.49× | 0.233 | 3.33× | ok |
| Adobe-C++/simple_types_constant_folding | 0.081 | 0.857 | 10.58× | 0.280 | 3.46× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.070 | 0.627 | 8.96× | 0.315 | 4.50× | ok |
| Adobe-C++/stepanov_abstraction | 0.051 | 0.270 | 5.29× | 0.154 | 3.02× | ok |
| Adobe-C++/stepanov_vector | 0.103 | 0.383 | 3.72× | 0.279 | 2.71× | ok |
| Bullet | 7.182 | 23.396 | 3.26× | 21.330 | 2.97× | ok |
| CLAMR | 3.326 | 13.084 | 3.93× | 9.800 | 2.95× | ok |
| CoyoteBench/almabench | 0.037 | 0.089 | 2.41× | 0.105 | 2.84× | ok |
| CoyoteBench/fftbench | 0.145 | 0.334 | 2.30× | 0.478 | 3.30× | ok |
| CoyoteBench/huffbench | 0.038 | 0.084 | 2.21× | 0.118 | 3.11× | ok |
| CoyoteBench/lpbench | 0.042 | 0.102 | 2.43× | 0.117 | 2.79× | ok |
| DOE/HACCKernels | 0.142 | 0.347 | 2.44× | 0.498 | 3.51× | ok |
| DOE/HPCCG | 0.974 | 2.192 | 2.25× | 3.085 | 3.17× | ok |
| DOE/PENNANT | 1.895 | 5.004 | 2.64× | 5.724 | 3.02× | ok |
| DOE/miniFE | 0.853 | 2.800 | 3.28× | 2.385 | 2.80× | ok |
| Misc-C++-EH/spirit | 0.564 | 3.178 | 5.63× | 2.564 | 4.55× | ok |
| Misc-C++-Large/ray | 0.128 | 0.351 | 2.74× | 0.429 | 3.35× | ok |
| Misc-C++-Large/sphereflake | 0.115 | 0.271 | 2.36× | 0.367 | 3.19× | ok |
| Misc-C++/bigfib | 0.161 | 0.492 | 3.06× | 0.461 | 2.86× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.122 | 3.05× | 0.119 | 2.97× | ok |
| Misc-C++/stepanov_container | 0.208 | 0.729 | 3.50× | 0.714 | 3.43× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.150 | 3.95× | 0.112 | 2.95× | ok |
| PAQ8p | 0.089 | 0.577 | 6.48× | 0.299 | 3.36× | ok |
| Prolangs-C++/life | 0.005 | 0.040 | — | 0.033 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.079 | 5.64× | 0.056 | 4.00× | ok |
| Prolangs-C++/primes | 0.007 | 0.029 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.092 | 0.216 | 2.35× | 0.267 | 2.90× | ok |
| Shootout-C++/ackermann | 0.106 | 0.204 | 1.92× | 0.299 | 2.82× | ok |
| Shootout-C++/ary3 | 0.103 | 0.250 | 2.43× | 0.280 | 2.72× | ok |
| Shootout-C++/fibo | 0.097 | 0.209 | 2.15× | 0.304 | 3.13× | ok |
| Shootout-C++/hash | 0.144 | 0.401 | 2.78× | 0.445 | 3.09× | ok |
| Shootout-C++/hash2 | 0.131 | 0.370 | 2.82× | 0.380 | 2.90× | ok |
| Shootout-C++/heapsort | 0.126 | 0.251 | 1.99× | 0.327 | 2.60× | ok |
| Shootout-C++/lists | 0.104 | 0.261 | 2.51× | 0.346 | 3.33× | ok |
| Shootout-C++/lists1 | 0.114 | 0.282 | 2.47× | 0.293 | 2.57× | ok |
| Shootout-C++/matrix | 0.092 | 0.208 | 2.26× | 0.257 | 2.79× | ok |
| Shootout-C++/methcall | 0.089 | 0.179 | 2.01× | 0.237 | 2.66× | ok |
| Shootout-C++/moments | 0.126 | 0.332 | 2.63× | 0.335 | 2.66× | ok |
| Shootout-C++/random | 0.110 | 0.237 | 2.15× | 0.308 | 2.80× | ok |
| Shootout-C++/sieve | 0.117 | 0.302 | 2.58× | 0.345 | 2.95× | ok |
| SmallPT | 0.037 | 0.100 | 2.70× | 0.107 | 2.89× | ok |
| Stanford/Bubblesort | 0.011 | 0.034 | 3.09× | 0.038 | 3.45× | ok |
| Stanford/FloatMM | 0.011 | 0.035 | 3.18× | 0.038 | 3.45× | ok |
| Stanford/Puzzle | 0.012 | 0.045 | 3.75× | 0.042 | 3.50× | ok |
| Stanford/Treesort | 0.011 | 0.036 | 3.27× | 0.039 | 3.55× | ok |
| bg/binarytrees/2 | 0.090 | 0.203 | 2.26× | 0.300 | 3.33× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.090 | 2.14× | 0.106 | 2.52× | ok |
| bg/fasta/1 | 0.073 | 0.158 | 2.16× | 0.171 | 2.34× | ok |
| bg/fasta/2 | 0.067 | 0.173 | 2.58× | 0.168 | 2.51× | ok |
| bg/fasta/3 | 0.123 | 0.271 | 2.20× | 0.330 | 2.68× | ok |
| bg/fasta/4 | 0.111 | 0.191 | 1.72× | 0.245 | 2.21× | ok |
| bg/fasta/6 | 0.190 | 0.510 | 2.68× | 0.618 | 3.25× | ok |
| bg/mandelbrot/0 | 0.206 | 0.568 | 2.76× | 0.627 | 3.04× | ok |
| bg/mandelbrot/2 | 0.116 | 0.295 | 2.54× | 0.349 | 3.01× | ok |
| bg/mandelbrot/3 | 0.135 | 0.292 | 2.16× | 0.339 | 2.51× | ok |
| bg/mandelbrot/5 | 0.058 | 0.158 | 2.72× | 0.144 | 2.48× | ok |
| bg/mandelbrot/7 | 0.061 | 0.152 | 2.49× | 0.169 | 2.77× | ok |
| bg/mandelbrot/9 | 0.061 | 0.161 | 2.64× | 0.151 | 2.48× | ok |
| bg/nbody/1 | 0.041 | 0.142 | 3.46× | 0.103 | 2.51× | ok |
| bg/nbody/2 | 0.032 | 0.081 | 2.53× | 0.103 | 3.22× | ok |
| bg/nbody/3 | 0.036 | 0.087 | 2.42× | 0.097 | 2.69× | ok |
| bg/nbody/6 | 0.037 | 0.134 | 3.62× | 0.113 | 3.05× | ok |
| bg/pidigits/4 | 0.161 | 0.403 | 2.50× | 0.501 | 3.11× | ok |
| bg/pidigits/5 | 0.103 | 0.225 | 2.18× | 0.338 | 3.28× | ok |
| bg/revcomp/1 | 0.108 | 0.277 | 2.56× | 0.336 | 3.11× | ok |
| bg/revcomp/5 | 0.106 | 0.290 | 2.74× | 0.340 | 3.21× | ok |
| bg/spectralnorm/1 | 0.158 | 0.354 | 2.24× | 0.455 | 2.88× | ok |
| box2d | 1.899 | 5.640 | 2.97× | 6.248 | 3.29× | ok |
| fmt | 0.687 | 3.001 | 4.37× | 2.531 | 3.68× | ok |
| hexxagon | 0.335 | 0.859 | 2.56× | 0.922 | 2.75× | ok |
| lambda | 0.061 | 0.371 | 6.08× | 0.256 | 4.20× | ok |
| minisat | 0.075 | 0.356 | 4.75× | 0.272 | 3.63× | ok |
| nlohmann-json | 0.507 | 2.240 | 4.42× | 2.189 | 4.32× | ok |
| pugixml | 0.338 | 1.741 | 5.15× | 1.152 | 3.41× | ok |
| pugixml-tests | 4.686 | 19.237 | 4.11× | 15.857 | 3.38× | ok |
| rapidjson | 0.152 | 0.618 | 4.07× | 0.436 | 2.87× | ok |
| re2 | 3.792 | 13.915 | 3.67× | 8.359 | 2.20× | ok |
| re2-test-re2 | 6.226 | 19.598 | 3.15× | 20.536 | 3.30× | ok |
| re2-test-search | 5.575 | 18.004 | 3.23× | 19.687 | 3.53× | ok |
| tramp3d-v4 | 0.908 | 8.068 | 8.89× | 3.229 | 3.56× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.175 | 1.109 | 6.34× | 0.674 | 3.85× | ok |
| Adobe-C++/loop_unroll | 0.661 | 7.185 | 10.87× | 5.454 | 8.25× | ok |
| Adobe-C++/simple_types_constant_folding | 0.358 | 3.897 | 10.89× | 3.047 | 8.51× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.306 | 2.959 | 9.67× | 2.345 | 7.66× | ok |
| Adobe-C++/stepanov_abstraction | 0.147 | 1.269 | 8.63× | 0.588 | 4.00× | ok |
| Adobe-C++/stepanov_vector | 0.161 | 1.614 | 10.02× | 0.681 | 4.23× | ok |
| Bullet | 8.724 | 48.196 | 5.52× | 36.770 | 4.21× | ok |
| CLAMR | 5.574 | 30.922 | 5.55× | 25.152 | 4.51× | ok |
| CoyoteBench/almabench | 0.041 | 0.210 | 5.12× | 0.151 | 3.68× | ok |
| CoyoteBench/fftbench | 0.184 | 0.546 | 2.97× | 0.583 | 3.17× | ok |
| CoyoteBench/huffbench | 0.051 | 0.304 | 5.96× | 0.159 | 3.12× | ok |
| CoyoteBench/lpbench | 0.056 | 0.257 | 4.59× | 0.236 | 4.21× | ok |
| DOE/HACCKernels | 0.154 | 0.490 | 3.18× | 0.486 | 3.16× | ok |
| DOE/HPCCG | 1.048 | 2.936 | 2.80× | 3.553 | 3.39× | ok |
| DOE/PENNANT | 2.274 | 7.838 | 3.45× | 7.117 | 3.13× | ok |
| DOE/miniFE | 1.175 | 5.534 | 4.71× | 4.015 | 3.42× | ok |
| Misc-C++-EH/spirit | 0.829 | 4.741 | 5.72× | 4.056 | 4.89× | ok |
| Misc-C++-Large/ray | 0.150 | 0.568 | 3.79× | 0.472 | 3.15× | ok |
| Misc-C++-Large/sphereflake | 0.143 | 0.935 | 6.54× | 0.449 | 3.14× | ok |
| Misc-C++/bigfib | 0.200 | 0.706 | 3.53× | 0.654 | 3.27× | ok |
| Misc-C++/oopack_v1p8 | 0.052 | 0.243 | 4.67× | 0.214 | 4.12× | ok |
| Misc-C++/stepanov_container | 0.287 | 1.156 | 4.03× | 1.175 | 4.09× | ok |
| Misc-C++/stepanov_v1p2 | 0.057 | 0.268 | 4.70× | 0.225 | 3.95× | ok |
| PAQ8p | 0.445 | 5.316 | 11.95× | 2.189 | 4.92× | ok |
| Prolangs-C++/life | 0.012 | 0.142 | 11.83× | 0.080 | 6.67× | ok |
| Prolangs-C++/ocean | 0.027 | 0.256 | 9.48× | 0.144 | 5.33× | ok |
| Prolangs-C++/primes | 0.010 | 0.044 | 4.40× | 0.042 | 4.20× | ok |
| Shootout-C++-EH/except | 0.095 | 0.255 | 2.68× | 0.327 | 3.44× | ok |
| Shootout-C++/ackermann | 0.096 | 0.260 | 2.71× | 0.311 | 3.24× | ok |
| Shootout-C++/ary3 | 0.103 | 0.299 | 2.90× | 0.333 | 3.23× | ok |
| Shootout-C++/fibo | 0.101 | 0.273 | 2.70× | 0.315 | 3.12× | ok |
| Shootout-C++/hash | 0.168 | 0.529 | 3.15× | 0.584 | 3.48× | ok |
| Shootout-C++/hash2 | 0.159 | 0.529 | 3.33× | 0.548 | 3.45× | ok |
| Shootout-C++/heapsort | 0.131 | 0.302 | 2.31× | 0.338 | 2.58× | ok |
| Shootout-C++/lists | 0.115 | 0.302 | 2.63× | 0.329 | 2.86× | ok |
| Shootout-C++/lists1 | 0.126 | 0.336 | 2.67× | 0.341 | 2.71× | ok |
| Shootout-C++/matrix | 0.098 | 0.276 | 2.82× | 0.380 | 3.88× | ok |
| Shootout-C++/methcall | 0.088 | 0.224 | 2.55× | 0.248 | 2.82× | ok |
| Shootout-C++/moments | 0.145 | 0.414 | 2.86× | 0.415 | 2.86× | ok |
| Shootout-C++/random | 0.115 | 0.265 | 2.30× | 0.317 | 2.76× | ok |
| Shootout-C++/sieve | 0.127 | 0.324 | 2.55× | 0.365 | 2.87× | ok |
| SmallPT | 0.050 | 0.377 | 7.54× | 0.206 | 4.12× | ok |
| Stanford/Bubblesort | 0.015 | 0.069 | 4.60× | 0.059 | 3.93× | ok |
| Stanford/FloatMM | 0.016 | 0.078 | 4.88× | 0.083 | 5.19× | ok |
| Stanford/Puzzle | 0.027 | 0.159 | 5.89× | 0.144 | 5.33× | ok |
| Stanford/Treesort | 0.018 | 0.107 | 5.94× | 0.065 | 3.61× | ok |
| bg/binarytrees/2 | 0.095 | 0.530 | 5.58× | 0.321 | 3.38× | ok |
| bg/fannkuchredux/3 | 0.049 | 0.148 | 3.02× | 0.140 | 2.86× | ok |
| bg/fasta/1 | 0.081 | 0.221 | 2.73× | 0.202 | 2.49× | ok |
| bg/fasta/2 | 0.084 | 0.222 | 2.64× | 0.244 | 2.90× | ok |
| bg/fasta/3 | 0.115 | 0.323 | 2.81× | 0.350 | 3.04× | ok |
| bg/fasta/4 | 0.098 | 0.258 | 2.63× | 0.297 | 3.03× | ok |
| bg/fasta/6 | 0.195 | 0.625 | 3.21× | 0.708 | 3.63× | ok |
| bg/mandelbrot/0 | 0.215 | 0.873 | 4.06× | 0.802 | 3.73× | ok |
| bg/mandelbrot/2 | 0.125 | 0.356 | 2.85× | 0.440 | 3.52× | ok |
| bg/mandelbrot/3 | 0.143 | 0.311 | 2.17× | 0.372 | 2.60× | ok |
| bg/mandelbrot/5 | 0.064 | 0.187 | 2.92× | 0.189 | 2.95× | ok |
| bg/mandelbrot/7 | 0.077 | 0.261 | 3.39× | 0.221 | 2.87× | ok |
| bg/mandelbrot/9 | 0.068 | 0.238 | 3.50× | 0.197 | 2.90× | ok |
| bg/nbody/1 | 0.054 | 0.203 | 3.76× | 0.206 | 3.81× | ok |
| bg/nbody/2 | 0.044 | 0.154 | 3.50× | 0.152 | 3.45× | ok |
| bg/nbody/3 | 0.039 | 0.162 | 4.15× | 0.135 | 3.46× | ok |
| bg/nbody/6 | 0.047 | 0.234 | 4.98× | 0.248 | 5.28× | ok |
| bg/pidigits/4 | 0.168 | 0.469 | 2.79× | 0.584 | 3.48× | ok |
| bg/pidigits/5 | 0.107 | 0.272 | 2.54× | 0.320 | 2.99× | ok |
| bg/revcomp/1 | 0.115 | 0.316 | 2.75× | 0.397 | 3.45× | ok |
| bg/revcomp/5 | 0.119 | 0.322 | 2.71× | 0.373 | 3.13× | ok |
| bg/spectralnorm/1 | 0.173 | 0.446 | 2.58× | 0.455 | 2.63× | ok |
| box2d | 2.314 | 9.669 | 4.18× | 7.499 | 3.24× | ok |
| fmt | 1.292 | 6.884 | 5.33× | 5.182 | 4.01× | ok |
| hexxagon | 0.374 | 1.324 | 3.54× | 1.390 | 3.72× | ok |
| lambda | 0.150 | 1.328 | 8.85× | 0.647 | 4.31× | ok |
| minisat | 0.204 | 1.254 | 6.15× | 0.810 | 3.97× | ok |
| nlohmann-json | 0.953 | 4.163 | 4.37× | 3.898 | 4.09× | ok |
| pugixml | 0.932 | 7.095 | 7.61× | 4.461 | 4.79× | ok |
| pugixml-tests | 6.946 | 44.683 | 6.43× | 30.344 | 4.37× | ok |
| rapidjson | 0.280 | 1.515 | 5.41× | 0.950 | 3.39× | ok |
| re2 | 3.828 | 23.913 | 6.25× | 12.545 | 3.28× | ok |
| re2-test-re2 | 7.790 | 33.540 | 4.31× | 29.624 | 3.80× | ok |
| re2-test-search | 7.873 | 30.968 | 3.93× | 27.527 | 3.50× | ok |
| tramp3d-v4 | 3.691 | 20.911 | 5.67× | 17.518 | 4.75× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.083 | 0.182 | 2.19× | 0.198 | 2.39× | ok |
| Adobe-C++/loop_unroll | 0.049 | 0.139 | 2.84× | 0.135 | 2.76× | ok |
| Adobe-C++/simple_types_constant_folding | 0.055 | 0.136 | 2.47× | 0.141 | 2.56× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.124 | 2.76× | 0.162 | 3.60× | ok |
| Adobe-C++/stepanov_abstraction | 0.042 | 0.105 | 2.50× | 0.118 | 2.81× | ok |
| Adobe-C++/stepanov_vector | 0.077 | 0.173 | 2.25× | 0.222 | 2.88× | ok |
| Bullet | 6.608 | 15.585 | 2.36× | 18.331 | 2.77× | ok |
| CLAMR | 2.938 | 7.002 | 2.38× | 7.550 | 2.57× | ok |
| CoyoteBench/almabench | 0.036 | 0.072 | 2.00× | 0.099 | 2.75× | ok |
| CoyoteBench/fftbench | 0.140 | 0.297 | 2.12× | 0.446 | 3.19× | ok |
| CoyoteBench/huffbench | 0.038 | 0.071 | 1.87× | 0.113 | 2.97× | ok |
| CoyoteBench/lpbench | 0.040 | 0.085 | 2.12× | 0.110 | 2.75× | ok |
| DOE/HACCKernels | 0.136 | 0.309 | 2.27× | 0.466 | 3.43× | ok |
| DOE/HPCCG | 0.953 | 1.800 | 1.89× | 2.871 | 3.01× | ok |
| DOE/PENNANT | 1.760 | 3.840 | 2.18× | 4.675 | 2.66× | ok |
| DOE/miniFE | 0.777 | 1.939 | 2.50× | 2.045 | 2.63× | ok |
| Misc-C++-EH/spirit | 0.408 | 1.152 | 2.82× | 1.651 | 4.05× | ok |
| Misc-C++-Large/ray | 0.123 | 0.285 | 2.32× | 0.390 | 3.17× | ok |
| Misc-C++-Large/sphereflake | 0.111 | 0.239 | 2.15× | 0.370 | 3.33× | ok |
| Misc-C++/bigfib | 0.146 | 0.332 | 2.27× | 0.391 | 2.68× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.086 | 2.26× | 0.106 | 2.79× | ok |
| Misc-C++/stepanov_container | 0.187 | 0.431 | 2.30× | 0.587 | 3.14× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.080 | 2.16× | 0.096 | 2.59× | ok |
| PAQ8p | 0.061 | 0.155 | 2.54× | 0.169 | 2.77× | ok |
| Prolangs-C++/life | 0.004 | 0.012 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.027 | 2.45× | 0.037 | 3.36× | ok |
| Prolangs-C++/primes | 0.007 | 0.021 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.205 | 2.25× | 0.252 | 2.77× | ok |
| Shootout-C++/ackermann | 0.106 | 0.206 | 1.94× | 0.288 | 2.72× | ok |
| Shootout-C++/ary3 | 0.099 | 0.224 | 2.26× | 0.260 | 2.63× | ok |
| Shootout-C++/fibo | 0.098 | 0.215 | 2.19× | 0.286 | 2.92× | ok |
| Shootout-C++/hash | 0.136 | 0.302 | 2.22× | 0.390 | 2.87× | ok |
| Shootout-C++/hash2 | 0.124 | 0.277 | 2.23× | 0.333 | 2.69× | ok |
| Shootout-C++/heapsort | 0.130 | 0.255 | 1.96× | 0.316 | 2.43× | ok |
| Shootout-C++/lists | 0.098 | 0.219 | 2.23× | 0.313 | 3.19× | ok |
| Shootout-C++/lists1 | 0.108 | 0.232 | 2.15× | 0.266 | 2.46× | ok |
| Shootout-C++/matrix | 0.091 | 0.204 | 2.24× | 0.245 | 2.69× | ok |
| Shootout-C++/methcall | 0.088 | 0.178 | 2.02× | 0.224 | 2.55× | ok |
| Shootout-C++/moments | 0.122 | 0.264 | 2.16× | 0.303 | 2.48× | ok |
| Shootout-C++/random | 0.110 | 0.239 | 2.17× | 0.294 | 2.67× | ok |
| Shootout-C++/sieve | 0.113 | 0.249 | 2.20× | 0.314 | 2.78× | ok |
| SmallPT | 0.036 | 0.064 | 1.78× | 0.096 | 2.67× | ok |
| Stanford/Bubblesort | 0.012 | 0.030 | 2.50× | 0.037 | 3.08× | ok |
| Stanford/FloatMM | 0.012 | 0.029 | 2.42× | 0.036 | 3.00× | ok |
| Stanford/Puzzle | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| Stanford/Treesort | 0.012 | 0.030 | 2.50× | 0.037 | 3.08× | ok |
| bg/binarytrees/2 | 0.089 | 0.200 | 2.25× | 0.280 | 3.15× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.077 | 1.83× | 0.098 | 2.33× | ok |
| bg/fasta/1 | 0.070 | 0.126 | 1.80× | 0.156 | 2.23× | ok |
| bg/fasta/2 | 0.064 | 0.139 | 2.17× | 0.155 | 2.42× | ok |
| bg/fasta/3 | 0.123 | 0.217 | 1.76× | 0.277 | 2.25× | ok |
| bg/fasta/4 | 0.107 | 0.186 | 1.74× | 0.274 | 2.56× | ok |
| bg/fasta/6 | 0.181 | 0.374 | 2.07× | 0.472 | 2.61× | ok |
| bg/mandelbrot/0 | 0.199 | 0.383 | 1.92× | 0.459 | 2.31× | ok |
| bg/mandelbrot/2 | 0.112 | 0.274 | 2.45× | 0.325 | 2.90× | ok |
| bg/mandelbrot/3 | 0.135 | 0.253 | 1.87× | 0.331 | 2.45× | ok |
| bg/mandelbrot/5 | 0.056 | 0.122 | 2.18× | 0.128 | 2.29× | ok |
| bg/mandelbrot/7 | 0.058 | 0.117 | 2.02× | 0.149 | 2.57× | ok |
| bg/mandelbrot/9 | 0.057 | 0.101 | 1.77× | 0.134 | 2.35× | ok |
| bg/nbody/1 | 0.037 | 0.081 | 2.19× | 0.088 | 2.38× | ok |
| bg/nbody/2 | 0.031 | 0.067 | 2.16× | 0.095 | 3.06× | ok |
| bg/nbody/3 | 0.036 | 0.070 | 1.94× | 0.091 | 2.53× | ok |
| bg/nbody/6 | 0.035 | 0.077 | 2.20× | 0.094 | 2.69× | ok |
| bg/pidigits/4 | 0.148 | 0.353 | 2.39× | 0.408 | 2.76× | ok |
| bg/pidigits/5 | 0.100 | 0.220 | 2.20× | 0.295 | 2.95× | ok |
| bg/revcomp/1 | 0.103 | 0.225 | 2.18× | 0.338 | 3.28× | ok |
| bg/revcomp/5 | 0.101 | 0.210 | 2.08× | 0.320 | 3.17× | ok |
| bg/spectralnorm/1 | 0.141 | 0.296 | 2.10× | 0.423 | 3.00× | ok |
| box2d | 1.850 | 3.927 | 2.12× | 4.241 | 2.29× | ok |
| fmt | 0.570 | 1.412 | 2.48× | 2.014 | 3.53× | ok |
| hexxagon | 0.323 | 0.789 | 2.44× | 0.883 | 2.73× | ok |
| lambda | 0.049 | 0.153 | 3.12× | 0.182 | 3.71× | ok |
| minisat | 0.064 | 0.160 | 2.50× | 0.199 | 3.11× | ok |
| nlohmann-json | 0.444 | 0.998 | 2.25× | 1.615 | 3.64× | ok |
| pugixml | 0.285 | 0.679 | 2.38× | 0.859 | 3.01× | ok |
| pugixml-tests | 3.975 | 9.601 | 2.42× | 11.922 | 3.00× | ok |
| rapidjson | 0.122 | 0.322 | 2.64× | 0.337 | 2.76× | ok |
| re2 | 3.622 | 8.299 | 2.29× | 7.096 | 1.96× | ok |
| re2-test-re2 | 5.688 | 12.762 | 2.24× | 17.264 | 3.04× | ok |
| re2-test-search | 5.557 | 12.504 | 2.25× | 17.351 | 3.12× | ok |
| tramp3d-v4 | 0.544 | 3.008 | 5.53× | 1.879 | 3.45× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
