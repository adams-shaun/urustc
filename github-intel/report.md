# Public benchmarks: Intel (GitHub)

Measured compiler: [`ec5ef690e`](https://github.com/urustc/urustc/commit/ec5ef690eb3d5d344480293d04a810a3569a9af4) · [CI run](https://github.com/urustc/urustc/actions/runs/52746381823) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.35× | 79 | 3.09× | 79 |
| Compile CPU, `-O0` | 3.12× | 79 | 3.34× | 79 |
| Compile CPU, `-O3` | 4.39× | 81 | 4.04× | 81 |
| Compile peak RSS, `-O0` | 1.42× | 81 | 2.26× | 81 |
| Compile peak RSS, `-O3` | 1.70× | 81 | 2.40× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.26× | 81 | 1.20× | 81 |
| Run CPU, `-O3` | 1.05× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.969 to 1.129; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.108 | 0.398 | 3.69× | 0.734 | 6.80× | ok |
| Adobe-C++/loop_unroll | 0.083 | 0.821 | 9.89× | 0.316 | 3.81× | ok |
| Adobe-C++/simple_types_constant_folding | 0.090 | 0.964 | 10.71× | 0.394 | 4.38× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.078 | 0.695 | 8.91× | 0.355 | 4.55× | ok |
| Adobe-C++/stepanov_abstraction | 0.061 | 0.277 | 4.54× | 0.234 | 3.84× | ok |
| Adobe-C++/stepanov_vector | 0.112 | 0.410 | 3.66× | 0.418 | 3.73× | ok |
| Bullet | 8.208 | 28.559 | 3.48× | 27.876 | 3.40× | ok |
| CLAMR | 3.983 | 14.521 | 3.65× | 15.345 | 3.85× | ok |
| CoyoteBench/almabench | 0.046 | 0.127 | 2.76× | 0.146 | 3.17× | ok |
| CoyoteBench/fftbench | 0.181 | 0.410 | 2.27× | 0.561 | 3.10× | ok |
| CoyoteBench/huffbench | 0.051 | 0.119 | 2.33× | 0.155 | 3.04× | ok |
| CoyoteBench/lpbench | 0.044 | 0.115 | 2.61× | 0.141 | 3.20× | ok |
| DOE/HACCKernels | 0.203 | 0.461 | 2.27× | 0.673 | 3.32× | ok |
| DOE/HPCCG | 1.202 | 2.806 | 2.33× | 3.473 | 2.89× | ok |
| DOE/PENNANT | 2.368 | 6.310 | 2.66× | 7.096 | 3.00× | ok |
| DOE/miniFE | 1.109 | 3.575 | 3.22× | 3.475 | 3.13× | ok |
| Misc-C++-EH/spirit | 0.799 | 3.946 | 4.94× | 3.603 | 4.51× | ok |
| Misc-C++-Large/ray | 0.181 | 0.483 | 2.67× | 0.590 | 3.26× | ok |
| Misc-C++-Large/sphereflake | 0.161 | 0.396 | 2.46× | 0.524 | 3.25× | ok |
| Misc-C++/bigfib | 0.208 | 0.665 | 3.20× | 0.749 | 3.60× | ok |
| Misc-C++/oopack_v1p8 | 0.052 | 0.150 | 2.88× | 0.141 | 2.71× | ok |
| Misc-C++/stepanov_container | 0.250 | 0.835 | 3.34× | 0.806 | 3.22× | ok |
| Misc-C++/stepanov_v1p2 | 0.050 | 0.168 | 3.36× | 0.145 | 2.90× | ok |
| PAQ8p | 0.101 | 0.700 | 6.93× | 0.364 | 3.60× | ok |
| Prolangs-C++/life | 0.006 | 0.046 | — | 0.043 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.098 | 5.76× | 0.076 | 4.47× | ok |
| Prolangs-C++/primes | 0.009 | 0.036 | — | 0.044 | — | ok |
| Shootout-C++-EH/except | 0.116 | 0.266 | 2.29× | 0.387 | 3.34× | ok |
| Shootout-C++/ackermann | 0.117 | 0.274 | 2.34× | 0.334 | 2.85× | ok |
| Shootout-C++/ary3 | 0.136 | 0.336 | 2.47× | 0.455 | 3.35× | ok |
| Shootout-C++/fibo | 0.119 | 0.269 | 2.26× | 0.359 | 3.02× | ok |
| Shootout-C++/hash | 0.162 | 0.460 | 2.84× | 0.508 | 3.14× | ok |
| Shootout-C++/hash2 | 0.171 | 0.449 | 2.63× | 0.543 | 3.18× | ok |
| Shootout-C++/heapsort | 0.142 | 0.347 | 2.44× | 0.439 | 3.09× | ok |
| Shootout-C++/lists | 0.129 | 0.333 | 2.58× | 0.392 | 3.04× | ok |
| Shootout-C++/lists1 | 0.136 | 0.403 | 2.96× | 0.435 | 3.20× | ok |
| Shootout-C++/matrix | 0.113 | 0.248 | 2.19× | 0.311 | 2.75× | ok |
| Shootout-C++/methcall | 0.109 | 0.246 | 2.26× | 0.348 | 3.19× | ok |
| Shootout-C++/moments | 0.179 | 0.436 | 2.44× | 0.458 | 2.56× | ok |
| Shootout-C++/random | 0.139 | 0.334 | 2.40× | 0.416 | 2.99× | ok |
| Shootout-C++/sieve | 0.157 | 0.358 | 2.28× | 0.485 | 3.09× | ok |
| SmallPT | 0.048 | 0.145 | 3.02× | 0.152 | 3.17× | ok |
| Stanford/Bubblesort | 0.013 | 0.041 | 3.15× | 0.050 | 3.85× | ok |
| Stanford/FloatMM | 0.015 | 0.046 | 3.07× | 0.053 | 3.53× | ok |
| Stanford/Puzzle | 0.015 | 0.054 | 3.60× | 0.055 | 3.67× | ok |
| Stanford/Treesort | 0.014 | 0.044 | 3.14× | 0.053 | 3.79× | ok |
| bg/binarytrees/2 | 0.121 | 0.258 | 2.13× | 0.415 | 3.43× | ok |
| bg/fannkuchredux/3 | 0.055 | 0.119 | 2.16× | 0.149 | 2.71× | ok |
| bg/fasta/1 | 0.084 | 0.205 | 2.44× | 0.226 | 2.69× | ok |
| bg/fasta/2 | 0.094 | 0.205 | 2.18× | 0.250 | 2.66× | ok |
| bg/fasta/3 | 0.130 | 0.288 | 2.22× | 0.383 | 2.95× | ok |
| bg/fasta/4 | 0.131 | 0.291 | 2.22× | 0.390 | 2.98× | ok |
| bg/fasta/6 | 0.233 | 0.619 | 2.66× | 0.766 | 3.29× | ok |
| bg/mandelbrot/0 | 0.242 | 0.751 | 3.10× | 0.710 | 2.93× | ok |
| bg/mandelbrot/2 | 0.143 | 0.402 | 2.81× | 0.423 | 2.96× | ok |
| bg/mandelbrot/3 | 0.161 | 0.344 | 2.14× | 0.474 | 2.94× | ok |
| bg/mandelbrot/5 | 0.077 | 0.162 | 2.10× | 0.224 | 2.91× | ok |
| bg/mandelbrot/7 | 0.078 | 0.201 | 2.58× | 0.259 | 3.32× | ok |
| bg/mandelbrot/9 | 0.073 | 0.169 | 2.32× | 0.191 | 2.62× | ok |
| bg/nbody/1 | 0.044 | 0.165 | 3.75× | 0.159 | 3.61× | ok |
| bg/nbody/2 | 0.047 | 0.114 | 2.43× | 0.139 | 2.96× | ok |
| bg/nbody/3 | 0.047 | 0.114 | 2.43× | 0.127 | 2.70× | ok |
| bg/nbody/6 | 0.045 | 0.164 | 3.64× | 0.169 | 3.76× | ok |
| bg/pidigits/4 | 0.209 | 0.531 | 2.54× | 0.681 | 3.26× | ok |
| bg/pidigits/5 | 0.123 | 0.299 | 2.43× | 0.388 | 3.15× | ok |
| bg/revcomp/1 | 0.142 | 0.365 | 2.57× | 0.491 | 3.46× | ok |
| bg/revcomp/5 | 0.131 | 0.343 | 2.62× | 0.450 | 3.44× | ok |
| bg/spectralnorm/1 | 0.199 | 0.438 | 2.20× | 0.624 | 3.14× | ok |
| box2d | 2.457 | 7.065 | 2.88× | 8.541 | 3.48× | ok |
| fmt | 0.827 | 3.999 | 4.84× | 3.572 | 4.32× | ok |
| hexxagon | 0.428 | 1.097 | 2.56× | 1.448 | 3.38× | ok |
| lambda | 0.084 | 0.471 | 5.61× | 0.368 | 4.38× | ok |
| minisat | 0.097 | 0.481 | 4.96× | 0.365 | 3.76× | ok |
| nlohmann-json | 0.619 | 3.064 | 4.95× | 3.150 | 5.09× | ok |
| pugixml | 0.391 | 2.131 | 5.45× | 1.737 | 4.44× | ok |
| pugixml-tests | 6.109 | 24.351 | 3.99× | 21.765 | 3.56× | ok |
| rapidjson | 0.198 | 0.743 | 3.75× | 0.631 | 3.19× | ok |
| re2 | 5.603 | 17.429 | 3.11× | 11.716 | 2.09× | ok |
| re2-test-re2 | 8.142 | 23.991 | 2.95× | 27.131 | 3.33× | ok |
| re2-test-search | 7.705 | 23.393 | 3.04× | 26.099 | 3.39× | ok |
| tramp3d-v4 | 1.227 | 13.565 | 11.06× | 4.896 | 3.99× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.219 | 1.375 | 6.28× | 0.916 | 4.18× | ok |
| Adobe-C++/loop_unroll | 0.790 | 8.849 | 11.20× | 7.527 | 9.53× | ok |
| Adobe-C++/simple_types_constant_folding | 0.420 | 4.795 | 11.42× | 3.683 | 8.77× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.359 | 3.489 | 9.72× | 2.872 | 8.00× | ok |
| Adobe-C++/stepanov_abstraction | 0.163 | 1.602 | 9.83× | 0.802 | 4.92× | ok |
| Adobe-C++/stepanov_vector | 0.187 | 2.424 | 12.96× | 1.031 | 5.51× | ok |
| Bullet | 10.322 | 61.808 | 5.99× | 48.521 | 4.70× | ok |
| CLAMR | 6.584 | 38.939 | 5.91× | 28.900 | 4.39× | ok |
| CoyoteBench/almabench | 0.050 | 0.264 | 5.28× | 0.187 | 3.74× | ok |
| CoyoteBench/fftbench | 0.194 | 0.667 | 3.44× | 0.759 | 3.91× | ok |
| CoyoteBench/huffbench | 0.056 | 0.347 | 6.20× | 0.239 | 4.27× | ok |
| CoyoteBench/lpbench | 0.065 | 0.267 | 4.11× | 0.341 | 5.25× | ok |
| DOE/HACCKernels | 0.199 | 0.626 | 3.15× | 0.704 | 3.54× | ok |
| DOE/HPCCG | 1.152 | 4.056 | 3.52× | 3.880 | 3.37× | ok |
| DOE/PENNANT | 2.861 | 10.723 | 3.75× | 9.558 | 3.34× | ok |
| DOE/miniFE | 1.453 | 6.831 | 4.70× | 6.451 | 4.44× | ok |
| Misc-C++-EH/spirit | 1.200 | 6.292 | 5.24× | 5.656 | 4.71× | ok |
| Misc-C++-Large/ray | 0.194 | 0.800 | 4.12× | 0.698 | 3.60× | ok |
| Misc-C++-Large/sphereflake | 0.178 | 1.273 | 7.15× | 0.575 | 3.23× | ok |
| Misc-C++/bigfib | 0.254 | 0.960 | 3.78× | 0.998 | 3.93× | ok |
| Misc-C++/oopack_v1p8 | 0.064 | 0.314 | 4.91× | 0.236 | 3.69× | ok |
| Misc-C++/stepanov_container | 0.322 | 1.369 | 4.25× | 1.416 | 4.40× | ok |
| Misc-C++/stepanov_v1p2 | 0.062 | 0.355 | 5.73× | 0.298 | 4.81× | ok |
| PAQ8p | 0.472 | 6.219 | 13.18× | 2.671 | 5.66× | ok |
| Prolangs-C++/life | 0.014 | 0.156 | 11.14× | 0.098 | 7.00× | ok |
| Prolangs-C++/ocean | 0.032 | 0.322 | 10.06× | 0.178 | 5.56× | ok |
| Prolangs-C++/primes | 0.011 | 0.054 | 4.91× | 0.053 | 4.82× | ok |
| Shootout-C++-EH/except | 0.118 | 0.315 | 2.67× | 0.406 | 3.44× | ok |
| Shootout-C++/ackermann | 0.120 | 0.341 | 2.84× | 0.392 | 3.27× | ok |
| Shootout-C++/ary3 | 0.137 | 0.390 | 2.85× | 0.482 | 3.52× | ok |
| Shootout-C++/fibo | 0.136 | 0.328 | 2.41× | 0.384 | 2.82× | ok |
| Shootout-C++/hash | 0.186 | 0.611 | 3.28× | 0.643 | 3.46× | ok |
| Shootout-C++/hash2 | 0.198 | 0.662 | 3.34× | 0.799 | 4.04× | ok |
| Shootout-C++/heapsort | 0.153 | 0.363 | 2.37× | 0.461 | 3.01× | ok |
| Shootout-C++/lists | 0.133 | 0.392 | 2.95× | 0.506 | 3.80× | ok |
| Shootout-C++/lists1 | 0.148 | 0.416 | 2.81× | 0.499 | 3.37× | ok |
| Shootout-C++/matrix | 0.111 | 0.329 | 2.96× | 0.490 | 4.41× | ok |
| Shootout-C++/methcall | 0.116 | 0.291 | 2.51× | 0.372 | 3.21× | ok |
| Shootout-C++/moments | 0.202 | 0.535 | 2.65× | 0.601 | 2.98× | ok |
| Shootout-C++/random | 0.144 | 0.382 | 2.65× | 0.482 | 3.35× | ok |
| Shootout-C++/sieve | 0.163 | 0.373 | 2.29× | 0.495 | 3.04× | ok |
| SmallPT | 0.058 | 0.486 | 8.38× | 0.289 | 4.98× | ok |
| Stanford/Bubblesort | 0.017 | 0.081 | 4.76× | 0.074 | 4.35× | ok |
| Stanford/FloatMM | 0.020 | 0.098 | 4.90× | 0.106 | 5.30× | ok |
| Stanford/Puzzle | 0.031 | 0.190 | 6.13× | 0.178 | 5.74× | ok |
| Stanford/Treesort | 0.020 | 0.128 | 6.40× | 0.094 | 4.70× | ok |
| bg/binarytrees/2 | 0.127 | 0.694 | 5.46× | 0.440 | 3.46× | ok |
| bg/fannkuchredux/3 | 0.061 | 0.191 | 3.13× | 0.189 | 3.10× | ok |
| bg/fasta/1 | 0.091 | 0.260 | 2.86× | 0.277 | 3.04× | ok |
| bg/fasta/2 | 0.101 | 0.281 | 2.78× | 0.312 | 3.09× | ok |
| bg/fasta/3 | 0.135 | 0.352 | 2.61× | 0.470 | 3.48× | ok |
| bg/fasta/4 | 0.132 | 0.300 | 2.27× | 0.368 | 2.79× | ok |
| bg/fasta/6 | 0.255 | 0.747 | 2.93× | 0.996 | 3.91× | ok |
| bg/mandelbrot/0 | 0.273 | 1.128 | 4.13× | 1.008 | 3.69× | ok |
| bg/mandelbrot/2 | 0.151 | 0.429 | 2.84× | 0.466 | 3.09× | ok |
| bg/mandelbrot/3 | 0.160 | 0.384 | 2.40× | 0.504 | 3.15× | ok |
| bg/mandelbrot/5 | 0.083 | 0.232 | 2.80× | 0.262 | 3.16× | ok |
| bg/mandelbrot/7 | 0.096 | 0.320 | 3.33× | 0.312 | 3.25× | ok |
| bg/mandelbrot/9 | 0.083 | 0.295 | 3.55× | 0.290 | 3.49× | ok |
| bg/nbody/1 | 0.064 | 0.274 | 4.28× | 0.255 | 3.98× | ok |
| bg/nbody/2 | 0.058 | 0.215 | 3.71× | 0.215 | 3.71× | ok |
| bg/nbody/3 | 0.053 | 0.186 | 3.51× | 0.174 | 3.28× | ok |
| bg/nbody/6 | 0.063 | 0.272 | 4.32× | 0.296 | 4.70× | ok |
| bg/pidigits/4 | 0.206 | 0.585 | 2.84× | 0.786 | 3.82× | ok |
| bg/pidigits/5 | 0.128 | 0.331 | 2.59× | 0.423 | 3.30× | ok |
| bg/revcomp/1 | 0.150 | 0.431 | 2.87× | 0.514 | 3.43× | ok |
| bg/revcomp/5 | 0.147 | 0.370 | 2.52× | 0.439 | 2.99× | ok |
| bg/spectralnorm/1 | 0.217 | 0.569 | 2.62× | 0.733 | 3.38× | ok |
| box2d | 2.904 | 12.109 | 4.17× | 11.413 | 3.93× | ok |
| fmt | 1.462 | 8.625 | 5.90× | 6.567 | 4.49× | ok |
| hexxagon | 0.501 | 1.725 | 3.44× | 1.911 | 3.81× | ok |
| lambda | 0.186 | 1.803 | 9.69× | 0.880 | 4.73× | ok |
| minisat | 0.219 | 1.611 | 7.36× | 1.064 | 4.86× | ok |
| nlohmann-json | 1.241 | 5.852 | 4.72× | 4.599 | 3.71× | ok |
| pugixml | 0.954 | 9.041 | 9.48× | 6.606 | 6.92× | ok |
| pugixml-tests | 8.788 | 56.953 | 6.48× | 41.943 | 4.77× | ok |
| rapidjson | 0.337 | 1.847 | 5.48× | 1.201 | 3.56× | ok |
| re2 | 4.791 | 29.778 | 6.22× | 16.965 | 3.54× | ok |
| re2-test-re2 | 9.519 | 44.186 | 4.64× | 37.966 | 3.99× | ok |
| re2-test-search | 9.312 | 38.961 | 4.18× | 33.082 | 3.55× | ok |
| tramp3d-v4 | 3.806 | 28.913 | 7.60× | 24.276 | 6.38× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.102 | 0.232 | 2.27× | 0.297 | 2.91× | ok |
| Adobe-C++/loop_unroll | 0.061 | 0.174 | 2.85× | 0.186 | 3.05× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.181 | 3.12× | 0.199 | 3.43× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.057 | 0.166 | 2.91× | 0.181 | 3.18× | ok |
| Adobe-C++/stepanov_abstraction | 0.050 | 0.113 | 2.26× | 0.181 | 3.62× | ok |
| Adobe-C++/stepanov_vector | 0.108 | 0.188 | 1.74× | 0.330 | 3.06× | ok |
| Bullet | 7.393 | 17.987 | 2.43× | 22.225 | 3.01× | ok |
| CLAMR | 3.515 | 8.609 | 2.45× | 12.751 | 3.63× | ok |
| CoyoteBench/almabench | 0.045 | 0.106 | 2.36× | 0.131 | 2.91× | ok |
| CoyoteBench/fftbench | 0.175 | 0.372 | 2.13× | 0.511 | 2.92× | ok |
| CoyoteBench/huffbench | 0.047 | 0.103 | 2.19× | 0.153 | 3.26× | ok |
| CoyoteBench/lpbench | 0.043 | 0.095 | 2.21× | 0.146 | 3.40× | ok |
| DOE/HACCKernels | 0.198 | 0.410 | 2.07× | 0.630 | 3.18× | ok |
| DOE/HPCCG | 1.168 | 2.415 | 2.07× | 3.186 | 2.73× | ok |
| DOE/PENNANT | 2.331 | 5.258 | 2.26× | 6.363 | 2.73× | ok |
| DOE/miniFE | 1.045 | 2.348 | 2.25× | 2.999 | 2.87× | ok |
| Misc-C++-EH/spirit | 0.583 | 1.442 | 2.47× | 2.398 | 4.11× | ok |
| Misc-C++-Large/ray | 0.174 | 0.403 | 2.32× | 0.539 | 3.10× | ok |
| Misc-C++-Large/sphereflake | 0.157 | 0.350 | 2.23× | 0.497 | 3.17× | ok |
| Misc-C++/bigfib | 0.190 | 0.455 | 2.39× | 0.665 | 3.50× | ok |
| Misc-C++/oopack_v1p8 | 0.050 | 0.115 | 2.30× | 0.128 | 2.56× | ok |
| Misc-C++/stepanov_container | 0.226 | 0.501 | 2.22× | 0.688 | 3.04× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.091 | 1.98× | 0.122 | 2.65× | ok |
| PAQ8p | 0.070 | 0.186 | 2.66× | 0.206 | 2.94× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.031 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.035 | 2.50× | 0.051 | 3.64× | ok |
| Prolangs-C++/primes | 0.009 | 0.025 | — | 0.038 | — | ok |
| Shootout-C++-EH/except | 0.112 | 0.267 | 2.38× | 0.374 | 3.34× | ok |
| Shootout-C++/ackermann | 0.115 | 0.285 | 2.48× | 0.317 | 2.76× | ok |
| Shootout-C++/ary3 | 0.131 | 0.310 | 2.37× | 0.389 | 2.97× | ok |
| Shootout-C++/fibo | 0.117 | 0.271 | 2.32× | 0.347 | 2.97× | ok |
| Shootout-C++/hash | 0.154 | 0.356 | 2.31× | 0.454 | 2.95× | ok |
| Shootout-C++/hash2 | 0.157 | 0.346 | 2.20× | 0.563 | 3.59× | ok |
| Shootout-C++/heapsort | 0.156 | 0.335 | 2.15× | 0.411 | 2.63× | ok |
| Shootout-C++/lists | 0.126 | 0.276 | 2.19× | 0.364 | 2.89× | ok |
| Shootout-C++/lists1 | 0.131 | 0.330 | 2.52× | 0.395 | 3.02× | ok |
| Shootout-C++/matrix | 0.110 | 0.247 | 2.25× | 0.301 | 2.74× | ok |
| Shootout-C++/methcall | 0.107 | 0.247 | 2.31× | 0.331 | 3.09× | ok |
| Shootout-C++/moments | 0.162 | 0.347 | 2.14× | 0.418 | 2.58× | ok |
| Shootout-C++/random | 0.138 | 0.333 | 2.41× | 0.401 | 2.91× | ok |
| Shootout-C++/sieve | 0.149 | 0.295 | 1.98× | 0.449 | 3.01× | ok |
| SmallPT | 0.045 | 0.097 | 2.16× | 0.145 | 3.22× | ok |
| Stanford/Bubblesort | 0.013 | 0.035 | 2.69× | 0.047 | 3.62× | ok |
| Stanford/FloatMM | 0.015 | 0.039 | 2.60× | 0.048 | 3.20× | ok |
| Stanford/Puzzle | 0.014 | 0.039 | 2.79× | 0.048 | 3.43× | ok |
| Stanford/Treesort | 0.014 | 0.036 | 2.57× | 0.048 | 3.43× | ok |
| bg/binarytrees/2 | 0.120 | 0.261 | 2.18× | 0.429 | 3.57× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.112 | 2.11× | 0.140 | 2.64× | ok |
| bg/fasta/1 | 0.077 | 0.164 | 2.13× | 0.210 | 2.73× | ok |
| bg/fasta/2 | 0.089 | 0.166 | 1.87× | 0.229 | 2.57× | ok |
| bg/fasta/3 | 0.126 | 0.270 | 2.14× | 0.370 | 2.94× | ok |
| bg/fasta/4 | 0.123 | 0.288 | 2.34× | 0.361 | 2.93× | ok |
| bg/fasta/6 | 0.209 | 0.445 | 2.13× | 0.713 | 3.41× | ok |
| bg/mandelbrot/0 | 0.217 | 0.511 | 2.35× | 0.632 | 2.91× | ok |
| bg/mandelbrot/2 | 0.139 | 0.370 | 2.66× | 0.388 | 2.79× | ok |
| bg/mandelbrot/3 | 0.157 | 0.353 | 2.25× | 0.434 | 2.76× | ok |
| bg/mandelbrot/5 | 0.073 | 0.130 | 1.78× | 0.203 | 2.78× | ok |
| bg/mandelbrot/7 | 0.071 | 0.147 | 2.07× | 0.203 | 2.86× | ok |
| bg/mandelbrot/9 | 0.068 | 0.142 | 2.09× | 0.168 | 2.47× | ok |
| bg/nbody/1 | 0.039 | 0.100 | 2.56× | 0.131 | 3.36× | ok |
| bg/nbody/2 | 0.046 | 0.097 | 2.11× | 0.130 | 2.83× | ok |
| bg/nbody/3 | 0.046 | 0.094 | 2.04× | 0.124 | 2.70× | ok |
| bg/nbody/6 | 0.042 | 0.100 | 2.38× | 0.122 | 2.90× | ok |
| bg/pidigits/4 | 0.205 | 0.471 | 2.30× | 0.611 | 2.98× | ok |
| bg/pidigits/5 | 0.122 | 0.297 | 2.43× | 0.371 | 3.04× | ok |
| bg/revcomp/1 | 0.138 | 0.281 | 2.04× | 0.418 | 3.03× | ok |
| bg/revcomp/5 | 0.127 | 0.268 | 2.11× | 0.406 | 3.20× | ok |
| bg/spectralnorm/1 | 0.193 | 0.401 | 2.08× | 0.543 | 2.81× | ok |
| box2d | 2.204 | 5.048 | 2.29× | 7.188 | 3.26× | ok |
| fmt | 0.744 | 1.825 | 2.45× | 2.768 | 3.72× | ok |
| hexxagon | 0.423 | 1.023 | 2.42× | 1.331 | 3.15× | ok |
| lambda | 0.067 | 0.209 | 3.12× | 0.265 | 3.96× | ok |
| minisat | 0.086 | 0.217 | 2.52× | 0.274 | 3.19× | ok |
| nlohmann-json | 0.483 | 1.505 | 3.12× | 2.427 | 5.02× | ok |
| pugixml | 0.317 | 0.905 | 2.85× | 1.264 | 3.99× | ok |
| pugixml-tests | 5.129 | 12.553 | 2.45× | 16.850 | 3.29× | ok |
| rapidjson | 0.157 | 0.404 | 2.57× | 0.514 | 3.27× | ok |
| re2 | 4.960 | 11.584 | 2.34× | 9.641 | 1.94× | ok |
| re2-test-re2 | 7.200 | 16.747 | 2.33× | 23.082 | 3.21× | ok |
| re2-test-search | 6.972 | 16.451 | 2.36× | 22.920 | 3.29× | ok |
| tramp3d-v4 | 0.708 | 4.203 | 5.94× | 2.908 | 4.11× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
