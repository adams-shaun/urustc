# Public benchmarks: Intel (GitHub)

Measured compiler: [`2b1a413ea`](https://github.com/urustc/urustc/commit/2b1a413ea592a60797be842811b3263e8b78e471) · [CI run](https://github.com/urustc/urustc/actions/runs/52015012447) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 79 | 2.79× | 79 |
| Compile CPU, `-O0` | 3.08× | 79 | 3.00× | 79 |
| Compile CPU, `-O3` | 4.28× | 80 | 3.70× | 80 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.04× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.12× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.15× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.961 to 1.019; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.099 | 0.353 | 3.57× | 0.240 | 2.42× | ok |
| Adobe-C++/loop_unroll | 0.073 | 0.764 | 10.47× | 0.267 | 3.66× | ok |
| Adobe-C++/simple_types_constant_folding | 0.086 | 0.896 | 10.42× | 0.377 | 4.38× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.074 | 0.644 | 8.70× | 0.266 | 3.59× | ok |
| Adobe-C++/stepanov_abstraction | 0.056 | 0.252 | 4.50× | 0.173 | 3.09× | ok |
| Adobe-C++/stepanov_vector | 0.104 | 0.384 | 3.69× | 0.282 | 2.71× | ok |
| Bullet | 6.464 | 23.308 | 3.61× | 20.520 | 3.17× | ok |
| CLAMR | 3.423 | 11.360 | 3.32× | 10.157 | 2.97× | ok |
| CoyoteBench/almabench | 0.042 | 0.099 | 2.36× | 0.103 | 2.45× | ok |
| CoyoteBench/fftbench | 0.148 | 0.308 | 2.08× | 0.387 | 2.61× | ok |
| CoyoteBench/huffbench | 0.044 | 0.082 | 1.86× | 0.111 | 2.52× | ok |
| CoyoteBench/lpbench | 0.036 | 0.100 | 2.78× | 0.101 | 2.81× | ok |
| DOE/HACCKernels | 0.151 | 0.354 | 2.34× | 0.428 | 2.83× | ok |
| DOE/HPCCG | 0.859 | 2.159 | 2.51× | 3.150 | 3.67× | ok |
| DOE/PENNANT | 1.984 | 5.708 | 2.88× | 6.000 | 3.02× | ok |
| DOE/miniFE | 0.886 | 2.886 | 3.26× | 2.792 | 3.15× | ok |
| Misc-C++-EH/spirit | 0.545 | 3.222 | 5.91× | 2.187 | 4.01× | ok |
| Misc-C++-Large/ray | 0.143 | 0.348 | 2.43× | 0.374 | 2.62× | ok |
| Misc-C++-Large/sphereflake | 0.128 | 0.305 | 2.38× | 0.319 | 2.49× | ok |
| Misc-C++/bigfib | 0.175 | 0.470 | 2.69× | 0.583 | 3.33× | ok |
| Misc-C++/oopack_v1p8 | 0.042 | 0.129 | 3.07× | 0.125 | 2.98× | ok |
| Misc-C++/stepanov_container | 0.218 | 0.765 | 3.51× | 0.721 | 3.31× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.164 | 4.10× | 0.118 | 2.95× | ok |
| PAQ8p | 0.094 | 0.620 | 6.60× | 0.318 | 3.38× | ok |
| Prolangs-C++/life | 0.005 | 0.042 | — | 0.036 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.084 | 6.46× | 0.057 | 4.38× | ok |
| Prolangs-C++/primes | 0.007 | 0.030 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.099 | 0.210 | 2.12× | 0.313 | 3.16× | ok |
| Shootout-C++/ackermann | 0.095 | 0.215 | 2.26× | 0.309 | 3.25× | ok |
| Shootout-C++/ary3 | 0.108 | 0.280 | 2.59× | 0.300 | 2.78× | ok |
| Shootout-C++/fibo | 0.101 | 0.217 | 2.15× | 0.307 | 3.04× | ok |
| Shootout-C++/hash | 0.150 | 0.409 | 2.73× | 0.461 | 3.07× | ok |
| Shootout-C++/hash2 | 0.138 | 0.385 | 2.79× | 0.389 | 2.82× | ok |
| Shootout-C++/heapsort | 0.132 | 0.256 | 1.94× | 0.341 | 2.58× | ok |
| Shootout-C++/lists | 0.107 | 0.270 | 2.52× | 0.305 | 2.85× | ok |
| Shootout-C++/lists1 | 0.129 | 0.295 | 2.29× | 0.348 | 2.70× | ok |
| Shootout-C++/matrix | 0.093 | 0.223 | 2.40× | 0.309 | 3.32× | ok |
| Shootout-C++/methcall | 0.095 | 0.213 | 2.24× | 0.269 | 2.83× | ok |
| Shootout-C++/moments | 0.153 | 0.348 | 2.27× | 0.344 | 2.25× | ok |
| Shootout-C++/random | 0.129 | 0.237 | 1.84× | 0.318 | 2.47× | ok |
| Shootout-C++/sieve | 0.122 | 0.287 | 2.35× | 0.361 | 2.96× | ok |
| SmallPT | 0.039 | 0.121 | 3.10× | 0.111 | 2.85× | ok |
| Stanford/Bubblesort | 0.012 | 0.035 | 2.92× | 0.039 | 3.25× | ok |
| Stanford/FloatMM | 0.012 | 0.037 | 3.08× | 0.039 | 3.25× | ok |
| Stanford/Puzzle | 0.013 | 0.046 | 3.54× | 0.043 | 3.31× | ok |
| Stanford/Treesort | 0.012 | 0.039 | 3.25× | 0.039 | 3.25× | ok |
| bg/binarytrees/2 | 0.096 | 0.211 | 2.20× | 0.279 | 2.91× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.092 | 1.74× | 0.109 | 2.06× | ok |
| bg/fasta/1 | 0.076 | 0.176 | 2.32× | 0.187 | 2.46× | ok |
| bg/fasta/2 | 0.073 | 0.168 | 2.30× | 0.174 | 2.38× | ok |
| bg/fasta/3 | 0.112 | 0.262 | 2.34× | 0.306 | 2.73× | ok |
| bg/fasta/4 | 0.103 | 0.201 | 1.95× | 0.231 | 2.24× | ok |
| bg/fasta/6 | 0.184 | 0.529 | 2.88× | 0.589 | 3.20× | ok |
| bg/mandelbrot/0 | 0.191 | 0.659 | 3.45× | 0.535 | 2.80× | ok |
| bg/mandelbrot/2 | 0.117 | 0.280 | 2.39× | 0.364 | 3.11× | ok |
| bg/mandelbrot/3 | 0.130 | 0.299 | 2.30× | 0.358 | 2.75× | ok |
| bg/mandelbrot/5 | 0.061 | 0.150 | 2.46× | 0.166 | 2.72× | ok |
| bg/mandelbrot/7 | 0.067 | 0.173 | 2.58× | 0.166 | 2.48× | ok |
| bg/mandelbrot/9 | 0.053 | 0.165 | 3.11× | 0.166 | 3.13× | ok |
| bg/nbody/1 | 0.039 | 0.140 | 3.59× | 0.120 | 3.08× | ok |
| bg/nbody/2 | 0.034 | 0.094 | 2.76× | 0.117 | 3.44× | ok |
| bg/nbody/3 | 0.038 | 0.094 | 2.47× | 0.101 | 2.66× | ok |
| bg/nbody/6 | 0.039 | 0.141 | 3.62× | 0.117 | 3.00× | ok |
| bg/pidigits/4 | 0.168 | 0.423 | 2.52× | 0.485 | 2.89× | ok |
| bg/pidigits/5 | 0.098 | 0.224 | 2.29× | 0.330 | 3.37× | ok |
| bg/revcomp/1 | 0.118 | 0.295 | 2.50× | 0.321 | 2.72× | ok |
| bg/revcomp/5 | 0.101 | 0.293 | 2.90× | 0.285 | 2.82× | ok |
| bg/spectralnorm/1 | 0.162 | 0.340 | 2.10× | 0.418 | 2.58× | ok |
| box2d | 1.944 | 5.749 | 2.96× | 6.106 | 3.14× | ok |
| fmt | 0.663 | 3.322 | 5.01× | 2.621 | 3.95× | ok |
| hexxagon | 0.350 | 0.760 | 2.17× | 0.958 | 2.74× | ok |
| lambda | 0.071 | 0.407 | 5.73× | 0.294 | 4.14× | ok |
| minisat | 0.094 | 0.398 | 4.23× | 0.287 | 3.05× | ok |
| nlohmann-json | 0.525 | 2.323 | 4.42× | 2.398 | 4.57× | ok |
| pugixml | 0.359 | 1.932 | 5.38× | 1.306 | 3.64× | ok |
| pugixml-tests | 4.664 | 19.944 | 4.28× | 15.635 | 3.35× | ok |
| rapidjson | 0.168 | 0.602 | 3.58× | 0.525 | 3.12× | ok |
| re2 | 2.865 | 14.251 | 4.97× | 8.629 | 3.01× | ok |
| re2-test-re2 | 6.523 | 20.172 | 3.09× | 21.527 | 3.30× | ok |
| re2-test-search | 6.374 | 19.069 | 2.99× | 19.607 | 3.08× | ok |
| tramp3d-v4 | 1.357 | 9.404 | 6.93× | 3.281 | 2.42× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.187 | 1.146 | 6.13× | 0.667 | 3.57× | ok |
| Adobe-C++/loop_unroll | 0.722 | 7.727 | 10.70× | 6.099 | 8.45× | ok |
| Adobe-C++/simple_types_constant_folding | 0.339 | 4.388 | 12.94× | 3.518 | 10.38× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.355 | 3.053 | 8.60× | 2.444 | 6.88× | ok |
| Adobe-C++/stepanov_abstraction | 0.154 | 1.509 | 9.80× | 0.610 | 3.96× | ok |
| Adobe-C++/stepanov_vector | 0.181 | 1.904 | 10.52× | 0.698 | 3.86× | ok |
| Bullet | 8.581 | 51.291 | 5.98× | 38.814 | 4.52× | ok |
| CLAMR | 5.910 | 30.989 | 5.24× | 24.597 | 4.16× | ok |
| CoyoteBench/almabench | 0.050 | 0.240 | 4.80× | 0.150 | 3.00× | ok |
| CoyoteBench/fftbench | 0.169 | 0.573 | 3.39× | 0.530 | 3.14× | ok |
| CoyoteBench/huffbench | 0.053 | 0.311 | 5.87× | 0.194 | 3.66× | ok |
| CoyoteBench/lpbench | 0.050 | 0.236 | 4.72× | 0.245 | 4.90× | ok |
| DOE/HACCKernels | 0.158 | 0.550 | 3.48× | 0.512 | 3.24× | ok |
| DOE/HPCCG | 0.932 | 3.076 | 3.30× | 3.596 | 3.86× | ok |
| DOE/PENNANT | 2.442 | 9.112 | 3.73× | 7.402 | 3.03× | ok |
| DOE/miniFE | 1.226 | 5.770 | 4.71× | 4.637 | 3.78× | ok |
| Misc-C++-EH/spirit | 1.004 | 4.726 | 4.71× | 4.019 | 4.00× | ok |
| Misc-C++-Large/ray | 0.156 | 0.660 | 4.23× | 0.450 | 2.88× | ok |
| Misc-C++-Large/sphereflake | 0.142 | 1.033 | 7.27× | 0.477 | 3.36× | ok |
| Misc-C++/bigfib | 0.197 | 0.738 | 3.75× | 0.742 | 3.77× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.257 | 4.85× | 0.227 | 4.28× | ok |
| Misc-C++/stepanov_container | 0.308 | 1.257 | 4.08× | 1.249 | 4.06× | ok |
| Misc-C++/stepanov_v1p2 | 0.053 | 0.277 | 5.23× | 0.241 | 4.55× | ok |
| PAQ8p | 0.469 | 5.429 | 11.58× | 2.303 | 4.91× | ok |
| Prolangs-C++/life | 0.013 | 0.132 | 10.15× | 0.087 | 6.69× | ok |
| Prolangs-C++/ocean | 0.029 | 0.267 | 9.21× | 0.148 | 5.10× | ok |
| Prolangs-C++/primes | 0.009 | 0.049 | — | 0.043 | — | ok |
| Shootout-C++-EH/except | 0.103 | 0.249 | 2.42× | 0.313 | 3.04× | ok |
| Shootout-C++/ackermann | 0.105 | 0.261 | 2.49× | 0.310 | 2.95× | ok |
| Shootout-C++/ary3 | 0.121 | 0.308 | 2.55× | 0.343 | 2.83× | ok |
| Shootout-C++/fibo | 0.105 | 0.281 | 2.68× | 0.324 | 3.09× | ok |
| Shootout-C++/hash | 0.175 | 0.555 | 3.17× | 0.603 | 3.45× | ok |
| Shootout-C++/hash2 | 0.164 | 0.552 | 3.37× | 0.570 | 3.48× | ok |
| Shootout-C++/heapsort | 0.139 | 0.315 | 2.27× | 0.352 | 2.53× | ok |
| Shootout-C++/lists | 0.112 | 0.308 | 2.75× | 0.349 | 3.12× | ok |
| Shootout-C++/lists1 | 0.136 | 0.353 | 2.60× | 0.401 | 2.95× | ok |
| Shootout-C++/matrix | 0.108 | 0.248 | 2.30× | 0.397 | 3.68× | ok |
| Shootout-C++/methcall | 0.109 | 0.257 | 2.36× | 0.335 | 3.07× | ok |
| Shootout-C++/moments | 0.147 | 0.426 | 2.90× | 0.429 | 2.92× | ok |
| Shootout-C++/random | 0.117 | 0.267 | 2.28× | 0.327 | 2.79× | ok |
| Shootout-C++/sieve | 0.131 | 0.380 | 2.90× | 0.393 | 3.00× | ok |
| SmallPT | 0.051 | 0.408 | 8.00× | 0.211 | 4.14× | ok |
| Stanford/Bubblesort | 0.015 | 0.070 | 4.67× | 0.061 | 4.07× | ok |
| Stanford/FloatMM | 0.017 | 0.082 | 4.82× | 0.087 | 5.12× | ok |
| Stanford/Puzzle | 0.028 | 0.164 | 5.86× | 0.151 | 5.39× | ok |
| Stanford/Treesort | 0.018 | 0.112 | 6.22× | 0.067 | 3.72× | ok |
| bg/binarytrees/2 | 0.098 | 0.548 | 5.59× | 0.317 | 3.23× | ok |
| bg/fannkuchredux/3 | 0.050 | 0.155 | 3.10× | 0.148 | 2.96× | ok |
| bg/fasta/1 | 0.084 | 0.228 | 2.71× | 0.239 | 2.85× | ok |
| bg/fasta/2 | 0.081 | 0.218 | 2.69× | 0.269 | 3.32× | ok |
| bg/fasta/3 | 0.117 | 0.304 | 2.60× | 0.398 | 3.40× | ok |
| bg/fasta/4 | 0.108 | 0.244 | 2.26× | 0.351 | 3.25× | ok |
| bg/fasta/6 | 0.204 | 0.633 | 3.10× | 0.664 | 3.25× | ok |
| bg/mandelbrot/0 | 0.225 | 0.848 | 3.77× | 0.906 | 4.03× | ok |
| bg/mandelbrot/2 | 0.127 | 0.355 | 2.80× | 0.412 | 3.24× | ok |
| bg/mandelbrot/3 | 0.132 | 0.334 | 2.53× | 0.379 | 2.87× | ok |
| bg/mandelbrot/5 | 0.067 | 0.203 | 3.03× | 0.195 | 2.91× | ok |
| bg/mandelbrot/7 | 0.078 | 0.278 | 3.56× | 0.216 | 2.77× | ok |
| bg/mandelbrot/9 | 0.063 | 0.236 | 3.75× | 0.221 | 3.51× | ok |
| bg/nbody/1 | 0.051 | 0.216 | 4.24× | 0.224 | 4.39× | ok |
| bg/nbody/2 | 0.045 | 0.178 | 3.96× | 0.161 | 3.58× | ok |
| bg/nbody/3 | 0.045 | 0.166 | 3.69× | 0.143 | 3.18× | ok |
| bg/nbody/6 | 0.051 | 0.226 | 4.43× | 0.247 | 4.84× | ok |
| bg/pidigits/4 | 0.173 | 0.476 | 2.75× | 0.544 | 3.14× | ok |
| bg/pidigits/5 | 0.101 | 0.269 | 2.66× | 0.368 | 3.64× | ok |
| bg/revcomp/1 | 0.123 | 0.366 | 2.98× | 0.382 | 3.11× | ok |
| bg/revcomp/5 | 0.112 | 0.306 | 2.73× | 0.329 | 2.94× | ok |
| bg/spectralnorm/1 | 0.174 | 0.478 | 2.75× | 0.546 | 3.14× | ok |
| box2d | 2.377 | 10.378 | 4.37× | 5.878 | 2.47× | ok |
| fmt | 1.375 | 7.257 | 5.28× | 5.414 | 3.94× | ok |
| hexxagon | 0.408 | 1.452 | 3.56× | 1.297 | 3.18× | ok |
| lambda | 0.163 | 1.556 | 9.55× | 0.748 | 4.59× | ok |
| minisat | 0.202 | 1.289 | 6.38× | 0.848 | 4.20× | ok |
| nlohmann-json | 1.005 | 4.342 | 4.32× | 3.801 | 3.78× | ok |
| pugixml | 1.070 | 7.417 | 6.93× | 4.995 | 4.67× | ok |
| pugixml-tests | 6.839 | 46.601 | 6.81× | 31.817 | 4.65× | ok |
| rapidjson | 0.314 | 1.657 | 5.28× | 0.994 | 3.17× | ok |
| re2 | 3.918 | 24.672 | 6.30× | 12.890 | 3.29× | ok |
| re2-test-re2 | 8.134 | 35.760 | 4.40× | 30.573 | 3.76× | ok |
| re2-test-search | 8.332 | 32.910 | 3.95× | 29.125 | 3.50× | ok |
| tramp3d-v4 | 3.401 | 27.608 | 8.12× | 17.827 | 5.24× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.096 | 0.189 | 1.97× | 0.208 | 2.17× | ok |
| Adobe-C++/loop_unroll | 0.050 | 0.143 | 2.86× | 0.175 | 3.50× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.137 | 2.36× | 0.141 | 2.43× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.050 | 0.130 | 2.60× | 0.141 | 2.82× | ok |
| Adobe-C++/stepanov_abstraction | 0.046 | 0.100 | 2.17× | 0.134 | 2.91× | ok |
| Adobe-C++/stepanov_vector | 0.094 | 0.172 | 1.83× | 0.227 | 2.41× | ok |
| Bullet | 5.777 | 15.096 | 2.61× | 16.537 | 2.86× | ok |
| CLAMR | 3.003 | 7.248 | 2.41× | 9.137 | 3.04× | ok |
| CoyoteBench/almabench | 0.041 | 0.081 | 1.98× | 0.098 | 2.39× | ok |
| CoyoteBench/fftbench | 0.146 | 0.274 | 1.88× | 0.357 | 2.45× | ok |
| CoyoteBench/huffbench | 0.044 | 0.070 | 1.59× | 0.106 | 2.41× | ok |
| CoyoteBench/lpbench | 0.036 | 0.080 | 2.22× | 0.096 | 2.67× | ok |
| DOE/HACCKernels | 0.149 | 0.315 | 2.11× | 0.398 | 2.67× | ok |
| DOE/HPCCG | 0.833 | 1.885 | 2.26× | 2.898 | 3.48× | ok |
| DOE/PENNANT | 1.767 | 3.866 | 2.19× | 4.900 | 2.77× | ok |
| DOE/miniFE | 0.811 | 1.950 | 2.40× | 2.376 | 2.93× | ok |
| Misc-C++-EH/spirit | 0.459 | 1.148 | 2.50× | 1.420 | 3.09× | ok |
| Misc-C++-Large/ray | 0.138 | 0.304 | 2.20× | 0.340 | 2.46× | ok |
| Misc-C++-Large/sphereflake | 0.124 | 0.271 | 2.19× | 0.301 | 2.43× | ok |
| Misc-C++/bigfib | 0.158 | 0.312 | 1.97× | 0.468 | 2.96× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.094 | 2.29× | 0.111 | 2.71× | ok |
| Misc-C++/stepanov_container | 0.196 | 0.447 | 2.28× | 0.608 | 3.10× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.088 | 2.32× | 0.108 | 2.84× | ok |
| PAQ8p | 0.062 | 0.171 | 2.76× | 0.182 | 2.94× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.029 | 2.64× | 0.037 | 3.36× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.101 | 0.210 | 2.08× | 0.299 | 2.96× | ok |
| Shootout-C++/ackermann | 0.095 | 0.218 | 2.29× | 0.297 | 3.13× | ok |
| Shootout-C++/ary3 | 0.104 | 0.259 | 2.49× | 0.280 | 2.69× | ok |
| Shootout-C++/fibo | 0.100 | 0.224 | 2.24× | 0.295 | 2.95× | ok |
| Shootout-C++/hash | 0.137 | 0.314 | 2.29× | 0.414 | 3.02× | ok |
| Shootout-C++/hash2 | 0.129 | 0.288 | 2.23× | 0.347 | 2.69× | ok |
| Shootout-C++/heapsort | 0.135 | 0.260 | 1.93× | 0.327 | 2.42× | ok |
| Shootout-C++/lists | 0.102 | 0.229 | 2.25× | 0.278 | 2.73× | ok |
| Shootout-C++/lists1 | 0.124 | 0.241 | 1.94× | 0.303 | 2.44× | ok |
| Shootout-C++/matrix | 0.090 | 0.222 | 2.47× | 0.289 | 3.21× | ok |
| Shootout-C++/methcall | 0.094 | 0.213 | 2.27× | 0.256 | 2.72× | ok |
| Shootout-C++/moments | 0.146 | 0.271 | 1.86× | 0.313 | 2.14× | ok |
| Shootout-C++/random | 0.132 | 0.252 | 1.91× | 0.303 | 2.30× | ok |
| Shootout-C++/sieve | 0.117 | 0.236 | 2.02× | 0.325 | 2.78× | ok |
| SmallPT | 0.037 | 0.080 | 2.16× | 0.112 | 3.03× | ok |
| Stanford/Bubblesort | 0.012 | 0.030 | 2.50× | 0.038 | 3.17× | ok |
| Stanford/FloatMM | 0.012 | 0.031 | 2.58× | 0.037 | 3.08× | ok |
| Stanford/Puzzle | 0.012 | 0.032 | 2.67× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.012 | 0.031 | 2.58× | 0.037 | 3.08× | ok |
| bg/binarytrees/2 | 0.094 | 0.208 | 2.21× | 0.265 | 2.82× | ok |
| bg/fannkuchredux/3 | 0.048 | 0.080 | 1.67× | 0.104 | 2.17× | ok |
| bg/fasta/1 | 0.073 | 0.143 | 1.96× | 0.169 | 2.32× | ok |
| bg/fasta/2 | 0.068 | 0.135 | 1.99× | 0.158 | 2.32× | ok |
| bg/fasta/3 | 0.109 | 0.249 | 2.28× | 0.288 | 2.64× | ok |
| bg/fasta/4 | 0.100 | 0.195 | 1.95× | 0.232 | 2.32× | ok |
| bg/fasta/6 | 0.167 | 0.384 | 2.30× | 0.527 | 3.16× | ok |
| bg/mandelbrot/0 | 0.171 | 0.430 | 2.51× | 0.471 | 2.75× | ok |
| bg/mandelbrot/2 | 0.115 | 0.262 | 2.28× | 0.337 | 2.93× | ok |
| bg/mandelbrot/3 | 0.129 | 0.301 | 2.33× | 0.342 | 2.65× | ok |
| bg/mandelbrot/5 | 0.059 | 0.123 | 2.08× | 0.142 | 2.41× | ok |
| bg/mandelbrot/7 | 0.063 | 0.137 | 2.17× | 0.145 | 2.30× | ok |
| bg/mandelbrot/9 | 0.051 | 0.120 | 2.35× | 0.144 | 2.82× | ok |
| bg/nbody/1 | 0.038 | 0.081 | 2.13× | 0.101 | 2.66× | ok |
| bg/nbody/2 | 0.034 | 0.077 | 2.26× | 0.103 | 3.03× | ok |
| bg/nbody/3 | 0.038 | 0.075 | 1.97× | 0.096 | 2.53× | ok |
| bg/nbody/6 | 0.037 | 0.076 | 2.05× | 0.099 | 2.68× | ok |
| bg/pidigits/4 | 0.166 | 0.383 | 2.31× | 0.451 | 2.72× | ok |
| bg/pidigits/5 | 0.103 | 0.246 | 2.39× | 0.311 | 3.02× | ok |
| bg/revcomp/1 | 0.111 | 0.215 | 1.94× | 0.291 | 2.62× | ok |
| bg/revcomp/5 | 0.099 | 0.219 | 2.21× | 0.265 | 2.68× | ok |
| bg/spectralnorm/1 | 0.143 | 0.308 | 2.15× | 0.426 | 2.98× | ok |
| box2d | 1.925 | 4.219 | 2.19× | 4.178 | 2.17× | ok |
| fmt | 0.596 | 1.483 | 2.49× | 2.090 | 3.51× | ok |
| hexxagon | 0.345 | 0.690 | 2.00× | 0.906 | 2.63× | ok |
| lambda | 0.054 | 0.171 | 3.17× | 0.206 | 3.81× | ok |
| minisat | 0.078 | 0.182 | 2.33× | 0.211 | 2.71× | ok |
| nlohmann-json | 0.419 | 1.173 | 2.80× | 1.770 | 4.22× | ok |
| pugixml | 0.278 | 0.721 | 2.59× | 0.956 | 3.44× | ok |
| pugixml-tests | 4.112 | 9.967 | 2.42× | 12.452 | 3.03× | ok |
| rapidjson | 0.132 | 0.314 | 2.38× | 0.401 | 3.04× | ok |
| re2 | 3.586 | 8.934 | 2.49× | 7.333 | 2.04× | ok |
| re2-test-re2 | 5.909 | 13.438 | 2.27× | 17.901 | 3.03× | ok |
| re2-test-search | 5.173 | 13.199 | 2.55× | 18.078 | 3.49× | ok |
| tramp3d-v4 | 0.556 | 1.978 | 3.56× | 1.935 | 3.48× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
