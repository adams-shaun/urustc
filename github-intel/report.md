# Public benchmarks: Intel (GitHub)

Measured compiler: [`0eaa909ab`](https://github.com/urustc/urustc/commit/0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd) · [CI run](https://github.com/urustc/urustc/actions/runs/52355717171) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.37× | 74 | 3.04× | 74 |
| Compile CPU, `-O0` | 3.27× | 74 | 3.21× | 74 |
| Compile CPU, `-O3` | 4.37× | 79 | 3.94× | 79 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.14× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.26× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.13× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.964 to 1.055; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.064 | 0.256 | 4.00× | 0.214 | 3.34× | ok |
| Adobe-C++/loop_unroll | 0.050 | 0.564 | 11.28× | 0.168 | 3.36× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.659 | 12.67× | 0.207 | 3.98× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.487 | 10.59× | 0.232 | 5.04× | ok |
| Adobe-C++/stepanov_abstraction | 0.033 | 0.192 | 5.82× | 0.112 | 3.39× | ok |
| Adobe-C++/stepanov_vector | 0.063 | 0.275 | 4.37× | 0.197 | 3.13× | ok |
| Bullet | 4.108 | 18.442 | 4.49× | 14.502 | 3.53× | ok |
| CLAMR | 2.254 | 9.780 | 4.34× | 7.074 | 3.14× | ok |
| CoyoteBench/almabench | 0.029 | 0.075 | 2.59× | 0.080 | 2.76× | ok |
| CoyoteBench/fftbench | 0.107 | 0.246 | 2.30× | 0.297 | 2.78× | ok |
| CoyoteBench/huffbench | 0.025 | 0.086 | 3.44× | 0.076 | 3.04× | ok |
| CoyoteBench/lpbench | 0.025 | 0.063 | 2.52× | 0.072 | 2.88× | ok |
| DOE/HACCKernels | 0.094 | 0.237 | 2.52× | 0.303 | 3.22× | ok |
| DOE/HPCCG | 0.683 | 1.479 | 2.17× | 1.852 | 2.71× | ok |
| DOE/PENNANT | 1.291 | 3.690 | 2.86× | 3.776 | 2.92× | ok |
| DOE/miniFE | 0.575 | 1.990 | 3.46× | 2.115 | 3.68× | ok |
| Misc-C++-EH/spirit | 0.441 | 2.470 | 5.60× | 1.701 | 3.86× | ok |
| Misc-C++-Large/ray | 0.094 | 0.261 | 2.78× | 0.322 | 3.43× | ok |
| Misc-C++-Large/sphereflake | 0.078 | 0.237 | 3.04× | 0.277 | 3.55× | ok |
| Misc-C++/bigfib | 0.101 | 0.372 | 3.68× | 0.402 | 3.98× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.086 | 2.97× | 0.090 | 3.10× | ok |
| Misc-C++/stepanov_container | 0.144 | 0.542 | 3.76× | 0.514 | 3.57× | ok |
| Misc-C++/stepanov_v1p2 | 0.026 | 0.110 | 4.23× | 0.087 | 3.35× | ok |
| PAQ8p | 0.064 | 0.453 | 7.08× | 0.198 | 3.09× | ok |
| Prolangs-C++/life | 0.003 | 0.029 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.056 | — | 0.048 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.060 | 0.140 | 2.33× | 0.193 | 3.22× | ok |
| Shootout-C++/ackermann | 0.069 | 0.154 | 2.23× | 0.227 | 3.29× | ok |
| Shootout-C++/ary3 | 0.070 | 0.178 | 2.54× | 0.243 | 3.47× | ok |
| Shootout-C++/fibo | 0.067 | 0.154 | 2.30× | 0.237 | 3.54× | ok |
| Shootout-C++/hash | 0.093 | 0.271 | 2.91× | 0.289 | 3.11× | ok |
| Shootout-C++/hash2 | 0.107 | 0.296 | 2.77× | 0.285 | 2.66× | ok |
| Shootout-C++/heapsort | 0.078 | 0.182 | 2.33× | 0.222 | 2.85× | ok |
| Shootout-C++/lists | 0.069 | 0.189 | 2.74× | 0.220 | 3.19× | ok |
| Shootout-C++/lists1 | 0.081 | 0.220 | 2.72× | 0.250 | 3.09× | ok |
| Shootout-C++/matrix | 0.063 | 0.150 | 2.38× | 0.190 | 3.02× | ok |
| Shootout-C++/methcall | 0.064 | 0.142 | 2.22× | 0.189 | 2.95× | ok |
| Shootout-C++/moments | 0.087 | 0.234 | 2.69× | 0.244 | 2.80× | ok |
| Shootout-C++/random | 0.077 | 0.170 | 2.21× | 0.239 | 3.10× | ok |
| Shootout-C++/sieve | 0.088 | 0.212 | 2.41× | 0.256 | 2.91× | ok |
| SmallPT | 0.026 | 0.082 | 3.15× | 0.082 | 3.15× | ok |
| Stanford/Bubblesort | 0.008 | 0.028 | — | 0.027 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.032 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.008 | 0.027 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.060 | 0.146 | 2.43× | 0.189 | 3.15× | ok |
| bg/fannkuchredux/3 | 0.028 | 0.067 | 2.39× | 0.078 | 2.79× | ok |
| bg/fasta/1 | 0.049 | 0.116 | 2.37× | 0.122 | 2.49× | ok |
| bg/fasta/2 | 0.046 | 0.111 | 2.41× | 0.133 | 2.89× | ok |
| bg/fasta/3 | 0.072 | 0.166 | 2.31× | 0.222 | 3.08× | ok |
| bg/fasta/4 | 0.066 | 0.140 | 2.12× | 0.169 | 2.56× | ok |
| bg/fasta/6 | 0.120 | 0.356 | 2.97× | 0.420 | 3.50× | ok |
| bg/mandelbrot/0 | 0.142 | 0.406 | 2.86× | 0.410 | 2.89× | ok |
| bg/mandelbrot/2 | 0.076 | 0.196 | 2.58× | 0.264 | 3.47× | ok |
| bg/mandelbrot/3 | 0.086 | 0.192 | 2.23× | 0.264 | 3.07× | ok |
| bg/mandelbrot/5 | 0.037 | 0.102 | 2.76× | 0.117 | 3.16× | ok |
| bg/mandelbrot/7 | 0.042 | 0.113 | 2.69× | 0.126 | 3.00× | ok |
| bg/mandelbrot/9 | 0.043 | 0.110 | 2.56× | 0.123 | 2.86× | ok |
| bg/nbody/1 | 0.026 | 0.096 | 3.69× | 0.086 | 3.31× | ok |
| bg/nbody/2 | 0.028 | 0.062 | 2.21× | 0.073 | 2.61× | ok |
| bg/nbody/3 | 0.024 | 0.068 | 2.83× | 0.070 | 2.92× | ok |
| bg/nbody/6 | 0.026 | 0.093 | 3.58× | 0.087 | 3.35× | ok |
| bg/pidigits/4 | 0.109 | 0.297 | 2.72× | 0.354 | 3.25× | ok |
| bg/pidigits/5 | 0.066 | 0.160 | 2.42× | 0.251 | 3.80× | ok |
| bg/revcomp/1 | 0.079 | 0.226 | 2.86× | 0.240 | 3.04× | ok |
| bg/revcomp/5 | 0.073 | 0.187 | 2.56× | 0.206 | 2.82× | ok |
| bg/spectralnorm/1 | 0.106 | 0.238 | 2.25× | 0.343 | 3.24× | ok |
| box2d | 1.353 | 3.967 | 2.93× | 4.198 | 3.10× | ok |
| fmt | 0.440 | 2.323 | 5.28× | 1.956 | 4.45× | ok |
| hexxagon | 0.237 | 0.535 | 2.26× | 0.716 | 3.02× | ok |
| lambda | 0.047 | 0.300 | 6.38× | 0.211 | 4.49× | ok |
| minisat | 0.059 | 0.290 | 4.92× | 0.220 | 3.73× | ok |
| nlohmann-json | 0.378 | 1.899 | 5.02× | 1.747 | 4.62× | ok |
| pugixml | 0.248 | 1.327 | 5.35× | 0.876 | 3.53× | ok |
| pugixml-tests | 3.238 | 14.804 | 4.57× | 12.445 | 3.84× | ok |
| rapidjson | 0.112 | 0.457 | 4.08× | 0.355 | 3.17× | ok |
| re2 | 2.813 | 10.768 | 3.83× | 6.412 | 2.28× | ok |
| re2-test-re2 | 4.597 | 14.219 | 3.09× | 15.540 | 3.38× | ok |
| re2-test-search | 4.672 | 13.722 | 2.94× | 13.713 | 2.94× | ok |
| tramp3d-v4 | 0.833 | 8.382 | 10.06× | 2.460 | 2.95× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.128 | 0.812 | 6.34× | 0.476 | 3.72× | ok |
| Adobe-C++/loop_unroll | 0.498 | 5.343 | 10.73× | 4.161 | 8.36× | ok |
| Adobe-C++/simple_types_constant_folding | 0.251 | 2.811 | 11.20× | 2.238 | 8.92× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.214 | 2.178 | 10.18× | 1.815 | 8.48× | ok |
| Adobe-C++/stepanov_abstraction | 0.105 | 1.095 | 10.43× | 0.527 | 5.02× | ok |
| Adobe-C++/stepanov_vector | 0.125 | 1.210 | 9.68× | 0.634 | 5.07× | ok |
| Bullet | 5.706 | 34.770 | 6.09× | 26.762 | 4.69× | ok |
| CLAMR | 3.908 | 23.755 | 6.08× | 16.808 | 4.30× | ok |
| CoyoteBench/almabench | 0.036 | 0.167 | 4.64× | 0.130 | 3.61× | ok |
| CoyoteBench/fftbench | 0.114 | 0.403 | 3.54× | 0.415 | 3.64× | ok |
| CoyoteBench/huffbench | 0.037 | 0.197 | 5.32× | 0.139 | 3.76× | ok |
| CoyoteBench/lpbench | 0.034 | 0.169 | 4.97× | 0.180 | 5.29× | ok |
| DOE/HACCKernels | 0.111 | 0.337 | 3.04× | 0.367 | 3.31× | ok |
| DOE/HPCCG | 0.742 | 2.505 | 3.38× | 2.172 | 2.93× | ok |
| DOE/PENNANT | 1.612 | 5.792 | 3.59× | 5.566 | 3.45× | ok |
| DOE/miniFE | 0.822 | 4.113 | 5.00× | 3.439 | 4.18× | ok |
| Misc-C++-EH/spirit | 0.567 | 3.319 | 5.85× | 2.789 | 4.92× | ok |
| Misc-C++-Large/ray | 0.112 | 0.467 | 4.17× | 0.373 | 3.33× | ok |
| Misc-C++-Large/sphereflake | 0.096 | 0.705 | 7.34× | 0.386 | 4.02× | ok |
| Misc-C++/bigfib | 0.128 | 0.543 | 4.24× | 0.536 | 4.19× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.180 | 4.86× | 0.166 | 4.49× | ok |
| Misc-C++/stepanov_container | 0.220 | 0.894 | 4.06× | 0.931 | 4.23× | ok |
| Misc-C++/stepanov_v1p2 | 0.039 | 0.194 | 4.97× | 0.198 | 5.08× | ok |
| PAQ8p | 0.326 | 3.899 | 11.96× | 1.482 | 4.55× | ok |
| Prolangs-C++/life | 0.009 | 0.094 | — | 0.060 | — | ok |
| Prolangs-C++/ocean | 0.020 | 0.184 | 9.20× | 0.124 | 6.20× | ok |
| Prolangs-C++/primes | 0.007 | 0.035 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.063 | 0.170 | 2.70× | 0.206 | 3.27× | ok |
| Shootout-C++/ackermann | 0.074 | 0.199 | 2.69× | 0.235 | 3.18× | ok |
| Shootout-C++/ary3 | 0.073 | 0.216 | 2.96× | 0.276 | 3.78× | ok |
| Shootout-C++/fibo | 0.073 | 0.201 | 2.75× | 0.209 | 2.86× | ok |
| Shootout-C++/hash | 0.111 | 0.368 | 3.32× | 0.387 | 3.49× | ok |
| Shootout-C++/hash2 | 0.137 | 0.443 | 3.23× | 0.416 | 3.04× | ok |
| Shootout-C++/heapsort | 0.078 | 0.209 | 2.68× | 0.235 | 3.01× | ok |
| Shootout-C++/lists | 0.076 | 0.231 | 3.04× | 0.246 | 3.24× | ok |
| Shootout-C++/lists1 | 0.089 | 0.260 | 2.92× | 0.294 | 3.30× | ok |
| Shootout-C++/matrix | 0.069 | 0.199 | 2.88× | 0.345 | 5.00× | ok |
| Shootout-C++/methcall | 0.064 | 0.186 | 2.91× | 0.207 | 3.23× | ok |
| Shootout-C++/moments | 0.098 | 0.292 | 2.98× | 0.381 | 3.89× | ok |
| Shootout-C++/random | 0.085 | 0.195 | 2.29× | 0.251 | 2.95× | ok |
| Shootout-C++/sieve | 0.086 | 0.231 | 2.69× | 0.281 | 3.27× | ok |
| SmallPT | 0.037 | 0.287 | 7.76× | 0.160 | 4.32× | ok |
| Stanford/Bubblesort | 0.010 | 0.050 | 5.00× | 0.042 | 4.20× | ok |
| Stanford/FloatMM | 0.012 | 0.058 | 4.83× | 0.064 | 5.33× | ok |
| Stanford/Puzzle | 0.021 | 0.116 | 5.52× | 0.108 | 5.14× | ok |
| Stanford/Treesort | 0.013 | 0.078 | 6.00× | 0.048 | 3.69× | ok |
| bg/binarytrees/2 | 0.070 | 0.393 | 5.61× | 0.210 | 3.00× | ok |
| bg/fannkuchredux/3 | 0.034 | 0.114 | 3.35× | 0.121 | 3.56× | ok |
| bg/fasta/1 | 0.057 | 0.152 | 2.67× | 0.160 | 2.81× | ok |
| bg/fasta/2 | 0.058 | 0.150 | 2.59× | 0.164 | 2.83× | ok |
| bg/fasta/3 | 0.079 | 0.220 | 2.78× | 0.264 | 3.34× | ok |
| bg/fasta/4 | 0.071 | 0.188 | 2.65× | 0.261 | 3.68× | ok |
| bg/fasta/6 | 0.127 | 0.480 | 3.78× | 0.513 | 4.04× | ok |
| bg/mandelbrot/0 | 0.171 | 0.627 | 3.67× | 0.653 | 3.82× | ok |
| bg/mandelbrot/2 | 0.099 | 0.242 | 2.44× | 0.275 | 2.78× | ok |
| bg/mandelbrot/3 | 0.089 | 0.239 | 2.69× | 0.277 | 3.11× | ok |
| bg/mandelbrot/5 | 0.044 | 0.144 | 3.27× | 0.154 | 3.50× | ok |
| bg/mandelbrot/7 | 0.051 | 0.179 | 3.51× | 0.169 | 3.31× | ok |
| bg/mandelbrot/9 | 0.045 | 0.180 | 4.00× | 0.167 | 3.71× | ok |
| bg/nbody/1 | 0.038 | 0.156 | 4.11× | 0.162 | 4.26× | ok |
| bg/nbody/2 | 0.032 | 0.119 | 3.72× | 0.109 | 3.41× | ok |
| bg/nbody/3 | 0.030 | 0.122 | 4.07× | 0.102 | 3.40× | ok |
| bg/nbody/6 | 0.035 | 0.155 | 4.43× | 0.170 | 4.86× | ok |
| bg/pidigits/4 | 0.117 | 0.304 | 2.60× | 0.424 | 3.62× | ok |
| bg/pidigits/5 | 0.077 | 0.191 | 2.48× | 0.268 | 3.48× | ok |
| bg/revcomp/1 | 0.084 | 0.230 | 2.74× | 0.314 | 3.74× | ok |
| bg/revcomp/5 | 0.080 | 0.233 | 2.91× | 0.239 | 2.99× | ok |
| bg/spectralnorm/1 | 0.125 | 0.322 | 2.58× | 0.414 | 3.31× | ok |
| box2d | 1.598 | 7.195 | 4.50× | 5.995 | 3.75× | ok |
| fmt | 0.916 | 5.192 | 5.67× | 4.010 | 4.38× | ok |
| hexxagon | 0.289 | 1.043 | 3.61× | 0.963 | 3.33× | ok |
| lambda | 0.121 | 1.118 | 9.24× | 0.560 | 4.63× | ok |
| minisat | 0.142 | 0.898 | 6.32× | 0.630 | 4.44× | ok |
| nlohmann-json | 0.701 | 3.209 | 4.58× | 3.019 | 4.31× | ok |
| pugixml | 0.685 | 5.466 | 7.98× | 3.332 | 4.86× | ok |
| pugixml-tests | 4.902 | 33.744 | 6.88× | 24.919 | 5.08× | ok |
| rapidjson | 0.200 | 1.145 | 5.72× | 0.668 | 3.34× | ok |
| re2 | 2.802 | 18.323 | 6.54× | 9.658 | 3.45× | ok |
| re2-test-re2 | 5.726 | 25.525 | 4.46× | 21.499 | 3.75× | ok |
| re2-test-search | 5.648 | 22.832 | 4.04× | 20.382 | 3.61× | ok |
| tramp3d-v4 | 2.273 | 23.069 | 10.15× | 13.281 | 5.84× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.058 | 0.140 | 2.41× | 0.183 | 3.16× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.100 | 2.94× | 0.100 | 2.94× | ok |
| Adobe-C++/simple_types_constant_folding | 0.036 | 0.101 | 2.81× | 0.106 | 2.94× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.033 | 0.092 | 2.79× | 0.117 | 3.55× | ok |
| Adobe-C++/stepanov_abstraction | 0.028 | 0.074 | 2.64× | 0.087 | 3.11× | ok |
| Adobe-C++/stepanov_vector | 0.054 | 0.121 | 2.24× | 0.160 | 2.96× | ok |
| Bullet | 3.739 | 10.949 | 2.93× | 12.169 | 3.25× | ok |
| CLAMR | 1.773 | 5.106 | 2.88× | 5.719 | 3.23× | ok |
| CoyoteBench/almabench | 0.030 | 0.063 | 2.10× | 0.074 | 2.47× | ok |
| CoyoteBench/fftbench | 0.093 | 0.215 | 2.31× | 0.279 | 3.00× | ok |
| CoyoteBench/huffbench | 0.026 | 0.061 | 2.35× | 0.075 | 2.88× | ok |
| CoyoteBench/lpbench | 0.025 | 0.051 | 2.04× | 0.070 | 2.80× | ok |
| DOE/HACCKernels | 0.094 | 0.207 | 2.20× | 0.284 | 3.02× | ok |
| DOE/HPCCG | 0.662 | 1.340 | 2.02× | 1.886 | 2.85× | ok |
| DOE/PENNANT | 1.255 | 2.851 | 2.27× | 3.353 | 2.67× | ok |
| DOE/miniFE | 0.521 | 1.195 | 2.29× | 1.843 | 3.54× | ok |
| Misc-C++-EH/spirit | 0.264 | 0.828 | 3.14× | 1.049 | 3.97× | ok |
| Misc-C++-Large/ray | 0.092 | 0.213 | 2.32× | 0.290 | 3.15× | ok |
| Misc-C++-Large/sphereflake | 0.079 | 0.205 | 2.59× | 0.261 | 3.30× | ok |
| Misc-C++/bigfib | 0.091 | 0.250 | 2.75× | 0.357 | 3.92× | ok |
| Misc-C++/oopack_v1p8 | 0.027 | 0.061 | 2.26× | 0.084 | 3.11× | ok |
| Misc-C++/stepanov_container | 0.135 | 0.327 | 2.42× | 0.437 | 3.24× | ok |
| Misc-C++/stepanov_v1p2 | 0.026 | 0.056 | 2.15× | 0.074 | 2.85× | ok |
| PAQ8p | 0.042 | 0.118 | 2.81× | 0.112 | 2.67× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.019 | — | 0.032 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.015 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.061 | 0.139 | 2.28× | 0.184 | 3.02× | ok |
| Shootout-C++/ackermann | 0.070 | 0.158 | 2.26× | 0.222 | 3.17× | ok |
| Shootout-C++/ary3 | 0.068 | 0.162 | 2.38× | 0.261 | 3.84× | ok |
| Shootout-C++/fibo | 0.070 | 0.161 | 2.30× | 0.319 | 4.56× | ok |
| Shootout-C++/hash | 0.089 | 0.205 | 2.30× | 0.259 | 2.91× | ok |
| Shootout-C++/hash2 | 0.101 | 0.220 | 2.18× | 0.254 | 2.51× | ok |
| Shootout-C++/heapsort | 0.079 | 0.192 | 2.43× | 0.212 | 2.68× | ok |
| Shootout-C++/lists | 0.067 | 0.158 | 2.36× | 0.201 | 3.00× | ok |
| Shootout-C++/lists1 | 0.077 | 0.178 | 2.31× | 0.227 | 2.95× | ok |
| Shootout-C++/matrix | 0.062 | 0.148 | 2.39× | 0.183 | 2.95× | ok |
| Shootout-C++/methcall | 0.064 | 0.141 | 2.20× | 0.180 | 2.81× | ok |
| Shootout-C++/moments | 0.084 | 0.183 | 2.18× | 0.226 | 2.69× | ok |
| Shootout-C++/random | 0.078 | 0.168 | 2.15× | 0.231 | 2.96× | ok |
| Shootout-C++/sieve | 0.076 | 0.174 | 2.29× | 0.235 | 3.09× | ok |
| SmallPT | 0.025 | 0.053 | 2.12× | 0.070 | 2.80× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.027 | — | ok |
| Stanford/FloatMM | 0.008 | 0.020 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.023 | — | 0.028 | — | ok |
| Stanford/Treesort | 0.008 | 0.021 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.061 | 0.141 | 2.31× | 0.185 | 3.03× | ok |
| bg/fannkuchredux/3 | 0.029 | 0.058 | 2.00× | 0.075 | 2.59× | ok |
| bg/fasta/1 | 0.048 | 0.093 | 1.94× | 0.113 | 2.35× | ok |
| bg/fasta/2 | 0.046 | 0.089 | 1.93× | 0.128 | 2.78× | ok |
| bg/fasta/3 | 0.073 | 0.160 | 2.19× | 0.210 | 2.88× | ok |
| bg/fasta/4 | 0.064 | 0.136 | 2.12× | 0.165 | 2.58× | ok |
| bg/fasta/6 | 0.111 | 0.254 | 2.29× | 0.370 | 3.33× | ok |
| bg/mandelbrot/0 | 0.129 | 0.304 | 2.36× | 0.359 | 2.78× | ok |
| bg/mandelbrot/2 | 0.075 | 0.180 | 2.40× | 0.248 | 3.31× | ok |
| bg/mandelbrot/3 | 0.084 | 0.188 | 2.24× | 0.264 | 3.14× | ok |
| bg/mandelbrot/5 | 0.037 | 0.085 | 2.30× | 0.109 | 2.95× | ok |
| bg/mandelbrot/7 | 0.040 | 0.083 | 2.08× | 0.116 | 2.90× | ok |
| bg/mandelbrot/9 | 0.042 | 0.080 | 1.90× | 0.113 | 2.69× | ok |
| bg/nbody/1 | 0.026 | 0.055 | 2.12× | 0.073 | 2.81× | ok |
| bg/nbody/2 | 0.028 | 0.053 | 1.89× | 0.071 | 2.54× | ok |
| bg/nbody/3 | 0.025 | 0.058 | 2.32× | 0.068 | 2.72× | ok |
| bg/nbody/6 | 0.026 | 0.056 | 2.15× | 0.078 | 3.00× | ok |
| bg/pidigits/4 | 0.109 | 0.258 | 2.37× | 0.328 | 3.01× | ok |
| bg/pidigits/5 | 0.071 | 0.155 | 2.18× | 0.203 | 2.86× | ok |
| bg/revcomp/1 | 0.078 | 0.173 | 2.22× | 0.217 | 2.78× | ok |
| bg/revcomp/5 | 0.070 | 0.172 | 2.46× | 0.230 | 3.29× | ok |
| bg/spectralnorm/1 | 0.099 | 0.219 | 2.21× | 0.322 | 3.25× | ok |
| box2d | 1.308 | 2.844 | 2.17× | 3.934 | 3.01× | ok |
| fmt | 0.405 | 1.072 | 2.65× | 1.527 | 3.77× | ok |
| hexxagon | 0.237 | 0.479 | 2.02× | 0.678 | 2.86× | ok |
| lambda | 0.038 | 0.120 | 3.16× | 0.150 | 3.95× | ok |
| minisat | 0.050 | 0.128 | 2.56× | 0.157 | 3.14× | ok |
| nlohmann-json | 0.296 | 0.886 | 2.99× | 1.323 | 4.47× | ok |
| pugixml | 0.193 | 0.497 | 2.58× | 0.678 | 3.51× | ok |
| pugixml-tests | 2.685 | 7.280 | 2.71× | 9.071 | 3.38× | ok |
| rapidjson | 0.090 | 0.237 | 2.63× | 0.258 | 2.87× | ok |
| re2 | 2.700 | 6.412 | 2.37× | 5.447 | 2.02× | ok |
| re2-test-re2 | 3.762 | 9.150 | 2.43× | 12.462 | 3.31× | ok |
| re2-test-search | 4.001 | 9.189 | 2.30× | 13.089 | 3.27× | ok |
| tramp3d-v4 | 0.407 | 2.178 | 5.35× | 1.425 | 3.50× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
