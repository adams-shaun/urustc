# Public benchmarks: Intel (GitHub)

Measured compiler: [`a39549a7a`](https://github.com/urustc/urustc/commit/a39549a7aade6387ab8cecca346ec5859ebbf656) · [CI run](https://github.com/urustc/urustc/actions/runs/52452491253) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.31× | 79 | 2.86× | 79 |
| Compile CPU, `-O0` | 3.13× | 79 | 3.08× | 79 |
| Compile CPU, `-O3` | 4.41× | 80 | 3.84× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.03× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.12× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.14× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.947 to 1.038; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.82× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/nbody/2 | 0.88× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.90× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.093 | 0.352 | 3.78× | 0.278 | 2.99× | ok |
| Adobe-C++/loop_unroll | 0.092 | 0.764 | 8.30× | 0.241 | 2.62× | ok |
| Adobe-C++/simple_types_constant_folding | 0.089 | 0.878 | 9.87× | 0.343 | 3.85× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.063 | 0.658 | 10.44× | 0.313 | 4.97× | ok |
| Adobe-C++/stepanov_abstraction | 0.049 | 0.243 | 4.96× | 0.174 | 3.55× | ok |
| Adobe-C++/stepanov_vector | 0.102 | 0.389 | 3.81× | 0.260 | 2.55× | ok |
| Bullet | 6.686 | 22.872 | 3.42× | 22.262 | 3.33× | ok |
| CLAMR | 3.575 | 11.900 | 3.33× | 10.136 | 2.84× | ok |
| CoyoteBench/almabench | 0.041 | 0.106 | 2.59× | 0.107 | 2.61× | ok |
| CoyoteBench/fftbench | 0.148 | 0.312 | 2.11× | 0.422 | 2.85× | ok |
| CoyoteBench/huffbench | 0.041 | 0.085 | 2.07× | 0.101 | 2.46× | ok |
| CoyoteBench/lpbench | 0.043 | 0.105 | 2.44× | 0.119 | 2.77× | ok |
| DOE/HACCKernels | 0.165 | 0.403 | 2.44× | 0.434 | 2.63× | ok |
| DOE/HPCCG | 0.847 | 2.169 | 2.56× | 2.595 | 3.06× | ok |
| DOE/PENNANT | 1.994 | 5.222 | 2.62× | 5.596 | 2.81× | ok |
| DOE/miniFE | 0.866 | 2.846 | 3.29× | 2.766 | 3.19× | ok |
| Misc-C++-EH/spirit | 0.601 | 3.525 | 5.87× | 2.203 | 3.67× | ok |
| Misc-C++-Large/ray | 0.130 | 0.366 | 2.82× | 0.381 | 2.93× | ok |
| Misc-C++-Large/sphereflake | 0.116 | 0.283 | 2.44× | 0.321 | 2.77× | ok |
| Misc-C++/bigfib | 0.148 | 0.467 | 3.16× | 0.449 | 3.03× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.125 | 3.05× | 0.126 | 3.07× | ok |
| Misc-C++/stepanov_container | 0.213 | 0.768 | 3.61× | 0.704 | 3.31× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.159 | 3.98× | 0.133 | 3.33× | ok |
| PAQ8p | 0.092 | 0.624 | 6.78× | 0.311 | 3.38× | ok |
| Prolangs-C++/life | 0.005 | 0.045 | — | 0.036 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.083 | 6.38× | 0.057 | 4.38× | ok |
| Prolangs-C++/primes | 0.007 | 0.030 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.106 | 0.225 | 2.12× | 0.278 | 2.62× | ok |
| Shootout-C++/ackermann | 0.094 | 0.213 | 2.27× | 0.278 | 2.96× | ok |
| Shootout-C++/ary3 | 0.109 | 0.261 | 2.39× | 0.298 | 2.73× | ok |
| Shootout-C++/fibo | 0.099 | 0.208 | 2.10× | 0.317 | 3.20× | ok |
| Shootout-C++/hash | 0.147 | 0.412 | 2.80× | 0.467 | 3.18× | ok |
| Shootout-C++/hash2 | 0.135 | 0.375 | 2.78× | 0.452 | 3.35× | ok |
| Shootout-C++/heapsort | 0.111 | 0.242 | 2.18× | 0.335 | 3.02× | ok |
| Shootout-C++/lists | 0.123 | 0.281 | 2.28× | 0.395 | 3.21× | ok |
| Shootout-C++/lists1 | 0.121 | 0.307 | 2.54× | 0.385 | 3.18× | ok |
| Shootout-C++/matrix | 0.108 | 0.216 | 2.00× | 0.333 | 3.08× | ok |
| Shootout-C++/methcall | 0.092 | 0.204 | 2.22× | 0.266 | 2.89× | ok |
| Shootout-C++/moments | 0.128 | 0.340 | 2.66× | 0.350 | 2.73× | ok |
| Shootout-C++/random | 0.111 | 0.235 | 2.12× | 0.314 | 2.83× | ok |
| Shootout-C++/sieve | 0.120 | 0.315 | 2.62× | 0.350 | 2.92× | ok |
| SmallPT | 0.039 | 0.121 | 3.10× | 0.114 | 2.92× | ok |
| Stanford/Bubblesort | 0.012 | 0.037 | 3.08× | 0.042 | 3.50× | ok |
| Stanford/FloatMM | 0.012 | 0.037 | 3.08× | 0.040 | 3.33× | ok |
| Stanford/Puzzle | 0.013 | 0.046 | 3.54× | 0.043 | 3.31× | ok |
| Stanford/Treesort | 0.012 | 0.038 | 3.17× | 0.041 | 3.42× | ok |
| bg/binarytrees/2 | 0.092 | 0.213 | 2.32× | 0.320 | 3.48× | ok |
| bg/fannkuchredux/3 | 0.044 | 0.097 | 2.20× | 0.109 | 2.48× | ok |
| bg/fasta/1 | 0.069 | 0.172 | 2.49× | 0.201 | 2.91× | ok |
| bg/fasta/2 | 0.074 | 0.179 | 2.42× | 0.175 | 2.36× | ok |
| bg/fasta/3 | 0.114 | 0.250 | 2.19× | 0.293 | 2.57× | ok |
| bg/fasta/4 | 0.101 | 0.213 | 2.11× | 0.246 | 2.44× | ok |
| bg/fasta/6 | 0.179 | 0.527 | 2.94× | 0.590 | 3.30× | ok |
| bg/mandelbrot/0 | 0.206 | 0.607 | 2.95× | 0.643 | 3.12× | ok |
| bg/mandelbrot/2 | 0.115 | 0.326 | 2.83× | 0.330 | 2.87× | ok |
| bg/mandelbrot/3 | 0.129 | 0.272 | 2.11× | 0.372 | 2.88× | ok |
| bg/mandelbrot/5 | 0.061 | 0.144 | 2.36× | 0.147 | 2.41× | ok |
| bg/mandelbrot/7 | 0.063 | 0.156 | 2.48× | 0.180 | 2.86× | ok |
| bg/mandelbrot/9 | 0.056 | 0.153 | 2.73× | 0.151 | 2.70× | ok |
| bg/nbody/1 | 0.036 | 0.135 | 3.75× | 0.119 | 3.31× | ok |
| bg/nbody/2 | 0.036 | 0.093 | 2.58× | 0.103 | 2.86× | ok |
| bg/nbody/3 | 0.035 | 0.094 | 2.69× | 0.101 | 2.89× | ok |
| bg/nbody/6 | 0.039 | 0.143 | 3.67× | 0.141 | 3.62× | ok |
| bg/pidigits/4 | 0.158 | 0.417 | 2.64× | 0.485 | 3.07× | ok |
| bg/pidigits/5 | 0.109 | 0.227 | 2.08× | 0.339 | 3.11× | ok |
| bg/revcomp/1 | 0.109 | 0.300 | 2.75× | 0.327 | 3.00× | ok |
| bg/revcomp/5 | 0.102 | 0.275 | 2.70× | 0.336 | 3.29× | ok |
| bg/spectralnorm/1 | 0.156 | 0.342 | 2.19× | 0.405 | 2.60× | ok |
| box2d | 1.977 | 6.029 | 3.05× | 6.452 | 3.26× | ok |
| fmt | 0.724 | 3.343 | 4.62× | 2.667 | 3.68× | ok |
| hexxagon | 0.329 | 0.751 | 2.28× | 0.973 | 2.96× | ok |
| lambda | 0.065 | 0.389 | 5.98× | 0.266 | 4.09× | ok |
| minisat | 0.092 | 0.369 | 4.01× | 0.286 | 3.11× | ok |
| nlohmann-json | 0.530 | 2.356 | 4.45× | 2.282 | 4.31× | ok |
| pugixml | 0.361 | 1.831 | 5.07× | 1.438 | 3.98× | ok |
| pugixml-tests | 4.824 | 20.041 | 4.15× | 16.777 | 3.48× | ok |
| rapidjson | 0.161 | 0.618 | 3.84× | 0.472 | 2.93× | ok |
| re2 | 3.842 | 14.800 | 3.85× | 8.699 | 2.26× | ok |
| re2-test-re2 | 6.204 | 20.774 | 3.35× | 19.985 | 3.22× | ok |
| re2-test-search | 6.202 | 19.498 | 3.14× | 19.905 | 3.21× | ok |
| tramp3d-v4 | 0.923 | 9.963 | 10.79× | 3.413 | 3.70× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.180 | 1.148 | 6.38× | 0.658 | 3.66× | ok |
| Adobe-C++/loop_unroll | 0.706 | 7.405 | 10.49× | 5.827 | 8.25× | ok |
| Adobe-C++/simple_types_constant_folding | 0.365 | 4.037 | 11.06× | 3.038 | 8.32× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.376 | 3.187 | 8.48× | 2.481 | 6.60× | ok |
| Adobe-C++/stepanov_abstraction | 0.162 | 1.301 | 8.03× | 0.609 | 3.76× | ok |
| Adobe-C++/stepanov_vector | 0.169 | 1.945 | 11.51× | 0.851 | 5.04× | ok |
| Bullet | 8.026 | 50.130 | 6.25× | 37.312 | 4.65× | ok |
| CLAMR | 5.544 | 32.414 | 5.85× | 22.898 | 4.13× | ok |
| CoyoteBench/almabench | 0.045 | 0.238 | 5.29× | 0.157 | 3.49× | ok |
| CoyoteBench/fftbench | 0.172 | 0.560 | 3.26× | 0.598 | 3.48× | ok |
| CoyoteBench/huffbench | 0.054 | 0.277 | 5.13× | 0.172 | 3.19× | ok |
| CoyoteBench/lpbench | 0.055 | 0.260 | 4.73× | 0.283 | 5.15× | ok |
| DOE/HACCKernels | 0.156 | 0.566 | 3.63× | 0.510 | 3.27× | ok |
| DOE/HPCCG | 0.922 | 3.103 | 3.37× | 3.476 | 3.77× | ok |
| DOE/PENNANT | 2.339 | 9.219 | 3.94× | 7.965 | 3.41× | ok |
| DOE/miniFE | 1.187 | 5.804 | 4.89× | 4.764 | 4.01× | ok |
| Misc-C++-EH/spirit | 0.793 | 5.024 | 6.34× | 4.616 | 5.82× | ok |
| Misc-C++-Large/ray | 0.137 | 0.595 | 4.34× | 0.447 | 3.26× | ok |
| Misc-C++-Large/sphereflake | 0.137 | 0.979 | 7.15× | 0.461 | 3.36× | ok |
| Misc-C++/bigfib | 0.183 | 0.680 | 3.72× | 0.685 | 3.74× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.245 | 4.62× | 0.226 | 4.26× | ok |
| Misc-C++/stepanov_container | 0.295 | 1.253 | 4.25× | 1.260 | 4.27× | ok |
| Misc-C++/stepanov_v1p2 | 0.051 | 0.295 | 5.78× | 0.238 | 4.67× | ok |
| PAQ8p | 0.447 | 5.385 | 12.05× | 2.493 | 5.58× | ok |
| Prolangs-C++/life | 0.013 | 0.132 | 10.15× | 0.085 | 6.54× | ok |
| Prolangs-C++/ocean | 0.028 | 0.269 | 9.61× | 0.146 | 5.21× | ok |
| Prolangs-C++/primes | 0.009 | 0.049 | — | 0.043 | — | ok |
| Shootout-C++-EH/except | 0.097 | 0.263 | 2.71× | 0.293 | 3.02× | ok |
| Shootout-C++/ackermann | 0.096 | 0.283 | 2.95× | 0.294 | 3.06× | ok |
| Shootout-C++/ary3 | 0.104 | 0.314 | 3.02× | 0.339 | 3.26× | ok |
| Shootout-C++/fibo | 0.103 | 0.283 | 2.75× | 0.310 | 3.01× | ok |
| Shootout-C++/hash | 0.169 | 0.549 | 3.25× | 0.512 | 3.03× | ok |
| Shootout-C++/hash2 | 0.162 | 0.555 | 3.43× | 0.603 | 3.72× | ok |
| Shootout-C++/heapsort | 0.115 | 0.291 | 2.53× | 0.313 | 2.72× | ok |
| Shootout-C++/lists | 0.119 | 0.361 | 3.03× | 0.396 | 3.33× | ok |
| Shootout-C++/lists1 | 0.132 | 0.365 | 2.77× | 0.415 | 3.14× | ok |
| Shootout-C++/matrix | 0.101 | 0.292 | 2.89× | 0.390 | 3.86× | ok |
| Shootout-C++/methcall | 0.097 | 0.252 | 2.60× | 0.304 | 3.13× | ok |
| Shootout-C++/moments | 0.141 | 0.419 | 2.97× | 0.429 | 3.04× | ok |
| Shootout-C++/random | 0.114 | 0.265 | 2.32× | 0.341 | 2.99× | ok |
| Shootout-C++/sieve | 0.132 | 0.342 | 2.59× | 0.384 | 2.91× | ok |
| SmallPT | 0.053 | 0.409 | 7.72× | 0.224 | 4.23× | ok |
| Stanford/Bubblesort | 0.015 | 0.074 | 4.93× | 0.063 | 4.20× | ok |
| Stanford/FloatMM | 0.017 | 0.083 | 4.88× | 0.086 | 5.06× | ok |
| Stanford/Puzzle | 0.028 | 0.163 | 5.82× | 0.150 | 5.36× | ok |
| Stanford/Treesort | 0.018 | 0.112 | 6.22× | 0.068 | 3.78× | ok |
| bg/binarytrees/2 | 0.097 | 0.553 | 5.70× | 0.354 | 3.65× | ok |
| bg/fannkuchredux/3 | 0.050 | 0.157 | 3.14× | 0.145 | 2.90× | ok |
| bg/fasta/1 | 0.078 | 0.212 | 2.72× | 0.252 | 3.23× | ok |
| bg/fasta/2 | 0.078 | 0.230 | 2.95× | 0.223 | 2.86× | ok |
| bg/fasta/3 | 0.127 | 0.305 | 2.40× | 0.411 | 3.24× | ok |
| bg/fasta/4 | 0.102 | 0.288 | 2.82× | 0.350 | 3.43× | ok |
| bg/fasta/6 | 0.199 | 0.615 | 3.09× | 0.709 | 3.56× | ok |
| bg/mandelbrot/0 | 0.240 | 0.884 | 3.68× | 0.860 | 3.58× | ok |
| bg/mandelbrot/2 | 0.124 | 0.352 | 2.84× | 0.488 | 3.94× | ok |
| bg/mandelbrot/3 | 0.123 | 0.322 | 2.62× | 0.392 | 3.19× | ok |
| bg/mandelbrot/5 | 0.066 | 0.191 | 2.89× | 0.200 | 3.03× | ok |
| bg/mandelbrot/7 | 0.075 | 0.267 | 3.56× | 0.234 | 3.12× | ok |
| bg/mandelbrot/9 | 0.071 | 0.255 | 3.59× | 0.223 | 3.14× | ok |
| bg/nbody/1 | 0.046 | 0.210 | 4.57× | 0.225 | 4.89× | ok |
| bg/nbody/2 | 0.047 | 0.176 | 3.74× | 0.163 | 3.47× | ok |
| bg/nbody/3 | 0.042 | 0.158 | 3.76× | 0.139 | 3.31× | ok |
| bg/nbody/6 | 0.051 | 0.231 | 4.53× | 0.229 | 4.49× | ok |
| bg/pidigits/4 | 0.164 | 0.471 | 2.87× | 0.548 | 3.34× | ok |
| bg/pidigits/5 | 0.107 | 0.273 | 2.55× | 0.367 | 3.43× | ok |
| bg/revcomp/1 | 0.128 | 0.363 | 2.84× | 0.383 | 2.99× | ok |
| bg/revcomp/5 | 0.110 | 0.309 | 2.81× | 0.324 | 2.95× | ok |
| bg/spectralnorm/1 | 0.159 | 0.474 | 2.98× | 0.473 | 2.97× | ok |
| box2d | 2.312 | 9.942 | 4.30× | 6.931 | 3.00× | ok |
| fmt | 1.320 | 7.272 | 5.51× | 5.405 | 4.09× | ok |
| hexxagon | 0.381 | 1.383 | 3.63× | 1.453 | 3.81× | ok |
| lambda | 0.154 | 1.382 | 8.97× | 0.676 | 4.39× | ok |
| minisat | 0.195 | 1.382 | 7.09× | 0.863 | 4.43× | ok |
| nlohmann-json | 0.952 | 4.387 | 4.61× | 4.107 | 4.31× | ok |
| pugixml | 0.961 | 7.484 | 7.79× | 5.476 | 5.70× | ok |
| pugixml-tests | 6.908 | 47.060 | 6.81× | 33.013 | 4.78× | ok |
| rapidjson | 0.287 | 1.580 | 5.51× | 1.011 | 3.52× | ok |
| re2 | 3.908 | 24.435 | 6.25× | 13.047 | 3.34× | ok |
| re2-test-re2 | 7.810 | 36.254 | 4.64× | 29.107 | 3.73× | ok |
| re2-test-search | 7.575 | 32.405 | 4.28× | 27.919 | 3.69× | ok |
| tramp3d-v4 | 3.253 | 30.269 | 9.30× | 18.632 | 5.73× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.085 | 0.189 | 2.22× | 0.191 | 2.25× | ok |
| Adobe-C++/loop_unroll | 0.056 | 0.140 | 2.50× | 0.172 | 3.07× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.146 | 2.52× | 0.138 | 2.38× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.131 | 2.91× | 0.160 | 3.56× | ok |
| Adobe-C++/stepanov_abstraction | 0.040 | 0.095 | 2.38× | 0.132 | 3.30× | ok |
| Adobe-C++/stepanov_vector | 0.083 | 0.173 | 2.08× | 0.209 | 2.52× | ok |
| Bullet | 6.118 | 13.704 | 2.24× | 18.654 | 3.05× | ok |
| CLAMR | 3.086 | 6.609 | 2.14× | 7.840 | 2.54× | ok |
| CoyoteBench/almabench | 0.040 | 0.088 | 2.20× | 0.097 | 2.43× | ok |
| CoyoteBench/fftbench | 0.138 | 0.278 | 2.01× | 0.391 | 2.83× | ok |
| CoyoteBench/huffbench | 0.040 | 0.071 | 1.77× | 0.095 | 2.38× | ok |
| CoyoteBench/lpbench | 0.042 | 0.085 | 2.02× | 0.112 | 2.67× | ok |
| DOE/HACCKernels | 0.158 | 0.356 | 2.25× | 0.399 | 2.53× | ok |
| DOE/HPCCG | 0.821 | 1.887 | 2.30× | 2.403 | 2.93× | ok |
| DOE/PENNANT | 1.878 | 3.967 | 2.11× | 4.998 | 2.66× | ok |
| DOE/miniFE | 0.797 | 1.895 | 2.38× | 2.382 | 2.99× | ok |
| Misc-C++-EH/spirit | 0.384 | 1.304 | 3.40× | 1.412 | 3.68× | ok |
| Misc-C++-Large/ray | 0.125 | 0.307 | 2.46× | 0.342 | 2.74× | ok |
| Misc-C++-Large/sphereflake | 0.113 | 0.249 | 2.20× | 0.301 | 2.66× | ok |
| Misc-C++/bigfib | 0.134 | 0.309 | 2.31× | 0.390 | 2.91× | ok |
| Misc-C++/oopack_v1p8 | 0.047 | 0.087 | 1.85× | 0.112 | 2.38× | ok |
| Misc-C++/stepanov_container | 0.191 | 0.456 | 2.39× | 0.605 | 3.17× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.084 | 2.27× | 0.113 | 3.05× | ok |
| PAQ8p | 0.062 | 0.168 | 2.71× | 0.175 | 2.82× | ok |
| Prolangs-C++/life | 0.004 | 0.014 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.028 | 2.55× | 0.037 | 3.36× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.108 | 0.207 | 1.92× | 0.264 | 2.44× | ok |
| Shootout-C++/ackermann | 0.092 | 0.216 | 2.35× | 0.266 | 2.89× | ok |
| Shootout-C++/ary3 | 0.104 | 0.239 | 2.30× | 0.278 | 2.67× | ok |
| Shootout-C++/fibo | 0.096 | 0.212 | 2.21× | 0.305 | 3.18× | ok |
| Shootout-C++/hash | 0.138 | 0.310 | 2.25× | 0.413 | 2.99× | ok |
| Shootout-C++/hash2 | 0.126 | 0.282 | 2.24× | 0.393 | 3.12× | ok |
| Shootout-C++/heapsort | 0.112 | 0.245 | 2.19× | 0.308 | 2.75× | ok |
| Shootout-C++/lists | 0.113 | 0.233 | 2.06× | 0.325 | 2.88× | ok |
| Shootout-C++/lists1 | 0.114 | 0.255 | 2.24× | 0.385 | 3.38× | ok |
| Shootout-C++/matrix | 0.104 | 0.216 | 2.08× | 0.257 | 2.47× | ok |
| Shootout-C++/methcall | 0.090 | 0.202 | 2.24× | 0.249 | 2.77× | ok |
| Shootout-C++/moments | 0.121 | 0.268 | 2.21× | 0.315 | 2.60× | ok |
| Shootout-C++/random | 0.111 | 0.270 | 2.43× | 0.302 | 2.72× | ok |
| Shootout-C++/sieve | 0.113 | 0.259 | 2.29× | 0.320 | 2.83× | ok |
| SmallPT | 0.036 | 0.078 | 2.17× | 0.102 | 2.83× | ok |
| Stanford/Bubblesort | 0.012 | 0.032 | 2.67× | 0.042 | 3.50× | ok |
| Stanford/FloatMM | 0.012 | 0.031 | 2.58× | 0.037 | 3.08× | ok |
| Stanford/Puzzle | 0.012 | 0.032 | 2.67× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.012 | 0.031 | 2.58× | 0.042 | 3.50× | ok |
| bg/binarytrees/2 | 0.090 | 0.210 | 2.33× | 0.295 | 3.28× | ok |
| bg/fannkuchredux/3 | 0.043 | 0.082 | 1.91× | 0.102 | 2.37× | ok |
| bg/fasta/1 | 0.065 | 0.132 | 2.03× | 0.159 | 2.45× | ok |
| bg/fasta/2 | 0.069 | 0.141 | 2.04× | 0.166 | 2.41× | ok |
| bg/fasta/3 | 0.097 | 0.236 | 2.43× | 0.323 | 3.33× | ok |
| bg/fasta/4 | 0.097 | 0.226 | 2.33× | 0.252 | 2.60× | ok |
| bg/fasta/6 | 0.187 | 0.380 | 2.03× | 0.476 | 2.55× | ok |
| bg/mandelbrot/0 | 0.184 | 0.410 | 2.23× | 0.565 | 3.07× | ok |
| bg/mandelbrot/2 | 0.113 | 0.265 | 2.35× | 0.305 | 2.70× | ok |
| bg/mandelbrot/3 | 0.127 | 0.262 | 2.06× | 0.354 | 2.79× | ok |
| bg/mandelbrot/5 | 0.058 | 0.121 | 2.09× | 0.135 | 2.33× | ok |
| bg/mandelbrot/7 | 0.059 | 0.112 | 1.90× | 0.159 | 2.69× | ok |
| bg/mandelbrot/9 | 0.052 | 0.111 | 2.13× | 0.134 | 2.58× | ok |
| bg/nbody/1 | 0.033 | 0.078 | 2.36× | 0.100 | 3.03× | ok |
| bg/nbody/2 | 0.035 | 0.077 | 2.20× | 0.096 | 2.74× | ok |
| bg/nbody/3 | 0.035 | 0.076 | 2.17× | 0.095 | 2.71× | ok |
| bg/nbody/6 | 0.037 | 0.088 | 2.38× | 0.114 | 3.08× | ok |
| bg/pidigits/4 | 0.157 | 0.376 | 2.39× | 0.452 | 2.88× | ok |
| bg/pidigits/5 | 0.097 | 0.221 | 2.28× | 0.317 | 3.27× | ok |
| bg/revcomp/1 | 0.104 | 0.244 | 2.35× | 0.296 | 2.85× | ok |
| bg/revcomp/5 | 0.096 | 0.211 | 2.20× | 0.306 | 3.19× | ok |
| bg/spectralnorm/1 | 0.142 | 0.313 | 2.20× | 0.383 | 2.70× | ok |
| box2d | 1.887 | 4.218 | 2.24× | 5.088 | 2.70× | ok |
| fmt | 0.602 | 1.489 | 2.47× | 2.082 | 3.46× | ok |
| hexxagon | 0.319 | 0.680 | 2.13× | 0.906 | 2.84× | ok |
| lambda | 0.051 | 0.160 | 3.14× | 0.189 | 3.71× | ok |
| minisat | 0.072 | 0.165 | 2.29× | 0.209 | 2.90× | ok |
| nlohmann-json | 0.409 | 1.102 | 2.69× | 1.739 | 4.25× | ok |
| pugixml | 0.290 | 0.700 | 2.41× | 1.024 | 3.53× | ok |
| pugixml-tests | 4.021 | 9.929 | 2.47× | 11.858 | 2.95× | ok |
| rapidjson | 0.127 | 0.337 | 2.65× | 0.370 | 2.91× | ok |
| re2 | 3.779 | 9.182 | 2.43× | 7.444 | 1.97× | ok |
| re2-test-re2 | 5.502 | 13.151 | 2.39× | 17.024 | 3.09× | ok |
| re2-test-search | 5.612 | 12.993 | 2.32× | 17.296 | 3.08× | ok |
| tramp3d-v4 | 0.780 | 2.995 | 3.84× | 1.983 | 2.54× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
