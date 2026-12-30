# Public benchmarks: Intel (GitHub)

Measured compiler: [`ec5ef690e`](https://github.com/urustc/urustc/commit/ec5ef690eb3d5d344480293d04a810a3569a9af4) · [CI run](https://github.com/urustc/urustc/actions/runs/52744780904) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 74 | 2.90× | 74 |
| Compile CPU, `-O0` | 3.16× | 74 | 3.10× | 74 |
| Compile CPU, `-O3` | 4.30× | 80 | 3.80× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.02× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.11× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.835 to 1.022; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.072 | 0.249 | 3.46× | 0.173 | 2.40× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.561 | 11.69× | 0.177 | 3.69× | ok |
| Adobe-C++/simple_types_constant_folding | 0.051 | 0.666 | 13.06× | 0.204 | 4.00× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.050 | 0.468 | 9.36× | 0.191 | 3.82× | ok |
| Adobe-C++/stepanov_abstraction | 0.038 | 0.189 | 4.97× | 0.108 | 2.84× | ok |
| Adobe-C++/stepanov_vector | 0.062 | 0.268 | 4.32× | 0.240 | 3.87× | ok |
| Bullet | 4.478 | 17.992 | 4.02× | 15.480 | 3.46× | ok |
| CLAMR | 2.580 | 9.604 | 3.72× | 7.038 | 2.73× | ok |
| CoyoteBench/almabench | 0.027 | 0.064 | 2.37× | 0.077 | 2.85× | ok |
| CoyoteBench/fftbench | 0.094 | 0.232 | 2.47× | 0.283 | 3.01× | ok |
| CoyoteBench/huffbench | 0.026 | 0.071 | 2.73× | 0.077 | 2.96× | ok |
| CoyoteBench/lpbench | 0.024 | 0.063 | 2.62× | 0.070 | 2.92× | ok |
| DOE/HACCKernels | 0.096 | 0.238 | 2.48× | 0.298 | 3.10× | ok |
| DOE/HPCCG | 0.657 | 1.622 | 2.47× | 1.842 | 2.80× | ok |
| DOE/PENNANT | 1.323 | 4.028 | 3.04× | 4.739 | 3.58× | ok |
| DOE/miniFE | 0.643 | 2.020 | 3.14× | 1.838 | 2.86× | ok |
| Misc-C++-EH/spirit | 0.459 | 2.304 | 5.02× | 1.900 | 4.14× | ok |
| Misc-C++-Large/ray | 0.095 | 0.240 | 2.53× | 0.301 | 3.17× | ok |
| Misc-C++-Large/sphereflake | 0.094 | 0.201 | 2.14× | 0.294 | 3.13× | ok |
| Misc-C++/bigfib | 0.112 | 0.357 | 3.19× | 0.390 | 3.48× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.091 | 3.25× | 0.094 | 3.36× | ok |
| Misc-C++/stepanov_container | 0.159 | 0.572 | 3.60× | 0.526 | 3.31× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.117 | 4.33× | 0.084 | 3.11× | ok |
| PAQ8p | 0.059 | 0.408 | 6.92× | 0.202 | 3.42× | ok |
| Prolangs-C++/life | 0.003 | 0.028 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.058 | — | 0.039 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.062 | 0.146 | 2.35× | 0.195 | 3.15× | ok |
| Shootout-C++/ackermann | 0.072 | 0.160 | 2.22× | 0.223 | 3.10× | ok |
| Shootout-C++/ary3 | 0.073 | 0.180 | 2.47× | 0.221 | 3.03× | ok |
| Shootout-C++/fibo | 0.072 | 0.158 | 2.19× | 0.226 | 3.14× | ok |
| Shootout-C++/hash | 0.106 | 0.299 | 2.82× | 0.322 | 3.04× | ok |
| Shootout-C++/hash2 | 0.093 | 0.264 | 2.84× | 0.281 | 3.02× | ok |
| Shootout-C++/heapsort | 0.093 | 0.189 | 2.03× | 0.263 | 2.83× | ok |
| Shootout-C++/lists | 0.071 | 0.188 | 2.65× | 0.289 | 4.07× | ok |
| Shootout-C++/lists1 | 0.080 | 0.213 | 2.66× | 0.236 | 2.95× | ok |
| Shootout-C++/matrix | 0.065 | 0.149 | 2.29× | 0.193 | 2.97× | ok |
| Shootout-C++/methcall | 0.063 | 0.142 | 2.25× | 0.190 | 3.02× | ok |
| Shootout-C++/moments | 0.095 | 0.251 | 2.64× | 0.253 | 2.66× | ok |
| Shootout-C++/random | 0.079 | 0.178 | 2.25× | 0.231 | 2.92× | ok |
| Shootout-C++/sieve | 0.085 | 0.221 | 2.60× | 0.275 | 3.24× | ok |
| SmallPT | 0.025 | 0.076 | 3.04× | 0.077 | 3.08× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.008 | 0.027 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.008 | 0.026 | — | 0.032 | — | ok |
| bg/binarytrees/2 | 0.067 | 0.161 | 2.40× | 0.194 | 2.90× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.073 | 2.28× | 0.086 | 2.69× | ok |
| bg/fasta/1 | 0.053 | 0.126 | 2.38× | 0.126 | 2.38× | ok |
| bg/fasta/2 | 0.050 | 0.117 | 2.34× | 0.145 | 2.90× | ok |
| bg/fasta/3 | 0.077 | 0.172 | 2.23× | 0.223 | 2.90× | ok |
| bg/fasta/4 | 0.065 | 0.143 | 2.20× | 0.186 | 2.86× | ok |
| bg/fasta/6 | 0.129 | 0.388 | 3.01× | 0.403 | 3.12× | ok |
| bg/mandelbrot/0 | 0.140 | 0.452 | 3.23× | 0.432 | 3.09× | ok |
| bg/mandelbrot/2 | 0.087 | 0.240 | 2.76× | 0.258 | 2.97× | ok |
| bg/mandelbrot/3 | 0.091 | 0.206 | 2.26× | 0.256 | 2.81× | ok |
| bg/mandelbrot/5 | 0.041 | 0.103 | 2.51× | 0.119 | 2.90× | ok |
| bg/mandelbrot/7 | 0.050 | 0.117 | 2.34× | 0.149 | 2.98× | ok |
| bg/mandelbrot/9 | 0.042 | 0.115 | 2.74× | 0.120 | 2.86× | ok |
| bg/nbody/1 | 0.028 | 0.095 | 3.39× | 0.086 | 3.07× | ok |
| bg/nbody/2 | 0.026 | 0.067 | 2.58× | 0.075 | 2.88× | ok |
| bg/nbody/3 | 0.029 | 0.066 | 2.28× | 0.074 | 2.55× | ok |
| bg/nbody/6 | 0.028 | 0.099 | 3.54× | 0.099 | 3.54× | ok |
| bg/pidigits/4 | 0.115 | 0.293 | 2.55× | 0.365 | 3.17× | ok |
| bg/pidigits/5 | 0.082 | 0.170 | 2.07× | 0.218 | 2.66× | ok |
| bg/revcomp/1 | 0.083 | 0.196 | 2.36× | 0.255 | 3.07× | ok |
| bg/revcomp/5 | 0.082 | 0.211 | 2.57× | 0.211 | 2.57× | ok |
| bg/spectralnorm/1 | 0.112 | 0.257 | 2.29× | 0.328 | 2.93× | ok |
| box2d | 1.303 | 4.045 | 3.10× | 3.883 | 2.98× | ok |
| fmt | 0.551 | 2.466 | 4.48× | 2.049 | 3.72× | ok |
| hexxagon | 0.235 | 0.665 | 2.83× | 0.741 | 3.15× | ok |
| lambda | 0.045 | 0.275 | 6.11× | 0.198 | 4.40× | ok |
| minisat | 0.064 | 0.261 | 4.08× | 0.229 | 3.58× | ok |
| nlohmann-json | 0.401 | 1.825 | 4.55× | 1.765 | 4.40× | ok |
| pugixml | 0.287 | 1.356 | 4.72× | 0.831 | 2.90× | ok |
| pugixml-tests | 3.460 | 14.619 | 4.23× | 12.298 | 3.55× | ok |
| rapidjson | 0.120 | 0.459 | 3.83× | 0.330 | 2.75× | ok |
| re2 | 2.525 | 10.797 | 4.28× | 6.505 | 2.58× | ok |
| re2-test-re2 | 4.402 | 15.174 | 3.45× | 15.064 | 3.42× | ok |
| re2-test-search | 4.380 | 13.707 | 3.13× | 14.184 | 3.24× | ok |
| tramp3d-v4 | 0.923 | 8.386 | 9.09× | 2.476 | 2.68× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.119 | 0.909 | 7.64× | 0.475 | 3.99× | ok |
| Adobe-C++/loop_unroll | 0.572 | 5.381 | 9.41× | 4.027 | 7.04× | ok |
| Adobe-C++/simple_types_constant_folding | 0.267 | 3.144 | 11.78× | 2.252 | 8.43× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.251 | 2.360 | 9.40× | 1.815 | 7.23× | ok |
| Adobe-C++/stepanov_abstraction | 0.118 | 1.035 | 8.77× | 0.424 | 3.59× | ok |
| Adobe-C++/stepanov_vector | 0.128 | 1.201 | 9.38× | 0.510 | 3.98× | ok |
| Bullet | 6.103 | 36.650 | 6.01× | 25.360 | 4.16× | ok |
| CLAMR | 4.019 | 23.751 | 5.91× | 18.207 | 4.53× | ok |
| CoyoteBench/almabench | 0.032 | 0.146 | 4.56× | 0.109 | 3.41× | ok |
| CoyoteBench/fftbench | 0.111 | 0.392 | 3.53× | 0.391 | 3.52× | ok |
| CoyoteBench/huffbench | 0.039 | 0.223 | 5.72× | 0.126 | 3.23× | ok |
| CoyoteBench/lpbench | 0.034 | 0.156 | 4.59× | 0.171 | 5.03× | ok |
| DOE/HACCKernels | 0.110 | 0.338 | 3.07× | 0.361 | 3.28× | ok |
| DOE/HPCCG | 0.673 | 2.465 | 3.66× | 2.143 | 3.18× | ok |
| DOE/PENNANT | 1.736 | 5.817 | 3.35× | 5.505 | 3.17× | ok |
| DOE/miniFE | 0.822 | 4.224 | 5.14× | 3.039 | 3.70× | ok |
| Misc-C++-EH/spirit | 0.663 | 3.829 | 5.78× | 3.535 | 5.33× | ok |
| Misc-C++-Large/ray | 0.104 | 0.440 | 4.23× | 0.357 | 3.43× | ok |
| Misc-C++-Large/sphereflake | 0.111 | 0.694 | 6.25× | 0.384 | 3.46× | ok |
| Misc-C++/bigfib | 0.141 | 0.518 | 3.67× | 0.553 | 3.92× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.164 | 4.43× | 0.177 | 4.78× | ok |
| Misc-C++/stepanov_container | 0.217 | 0.883 | 4.07× | 0.783 | 3.61× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.196 | 4.90× | 0.208 | 5.20× | ok |
| PAQ8p | 0.321 | 3.540 | 11.03× | 1.493 | 4.65× | ok |
| Prolangs-C++/life | 0.010 | 0.093 | 9.30× | 0.070 | 7.00× | ok |
| Prolangs-C++/ocean | 0.020 | 0.186 | 9.30× | 0.106 | 5.30× | ok |
| Prolangs-C++/primes | 0.008 | 0.033 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.174 | 2.68× | 0.207 | 3.18× | ok |
| Shootout-C++/ackermann | 0.075 | 0.201 | 2.68× | 0.225 | 3.00× | ok |
| Shootout-C++/ary3 | 0.073 | 0.217 | 2.97× | 0.242 | 3.32× | ok |
| Shootout-C++/fibo | 0.074 | 0.203 | 2.74× | 0.251 | 3.39× | ok |
| Shootout-C++/hash | 0.124 | 0.406 | 3.27× | 0.454 | 3.66× | ok |
| Shootout-C++/hash2 | 0.113 | 0.388 | 3.43× | 0.442 | 3.91× | ok |
| Shootout-C++/heapsort | 0.099 | 0.228 | 2.30× | 0.310 | 3.13× | ok |
| Shootout-C++/lists | 0.095 | 0.218 | 2.29× | 0.248 | 2.61× | ok |
| Shootout-C++/lists1 | 0.088 | 0.257 | 2.92× | 0.277 | 3.15× | ok |
| Shootout-C++/matrix | 0.070 | 0.202 | 2.89× | 0.283 | 4.04× | ok |
| Shootout-C++/methcall | 0.068 | 0.175 | 2.57× | 0.204 | 3.00× | ok |
| Shootout-C++/moments | 0.106 | 0.313 | 2.95× | 0.318 | 3.00× | ok |
| Shootout-C++/random | 0.083 | 0.191 | 2.30× | 0.242 | 2.92× | ok |
| Shootout-C++/sieve | 0.097 | 0.259 | 2.67× | 0.301 | 3.10× | ok |
| SmallPT | 0.037 | 0.277 | 7.49× | 0.152 | 4.11× | ok |
| Stanford/Bubblesort | 0.011 | 0.051 | 4.64× | 0.048 | 4.36× | ok |
| Stanford/FloatMM | 0.013 | 0.063 | 4.85× | 0.068 | 5.23× | ok |
| Stanford/Puzzle | 0.021 | 0.120 | 5.71× | 0.109 | 5.19× | ok |
| Stanford/Treesort | 0.013 | 0.078 | 6.00× | 0.053 | 4.08× | ok |
| bg/binarytrees/2 | 0.072 | 0.410 | 5.69× | 0.213 | 2.96× | ok |
| bg/fannkuchredux/3 | 0.039 | 0.119 | 3.05× | 0.117 | 3.00× | ok |
| bg/fasta/1 | 0.060 | 0.164 | 2.73× | 0.164 | 2.73× | ok |
| bg/fasta/2 | 0.060 | 0.154 | 2.57× | 0.174 | 2.90× | ok |
| bg/fasta/3 | 0.084 | 0.213 | 2.54× | 0.283 | 3.37× | ok |
| bg/fasta/4 | 0.068 | 0.200 | 2.94× | 0.276 | 4.06× | ok |
| bg/fasta/6 | 0.151 | 0.446 | 2.95× | 0.493 | 3.26× | ok |
| bg/mandelbrot/0 | 0.172 | 0.684 | 3.98× | 0.656 | 3.81× | ok |
| bg/mandelbrot/2 | 0.088 | 0.252 | 2.86× | 0.286 | 3.25× | ok |
| bg/mandelbrot/3 | 0.094 | 0.234 | 2.49× | 0.281 | 2.99× | ok |
| bg/mandelbrot/5 | 0.056 | 0.149 | 2.66× | 0.145 | 2.59× | ok |
| bg/mandelbrot/7 | 0.050 | 0.177 | 3.54× | 0.171 | 3.42× | ok |
| bg/mandelbrot/9 | 0.048 | 0.182 | 3.79× | 0.163 | 3.40× | ok |
| bg/nbody/1 | 0.038 | 0.158 | 4.16× | 0.162 | 4.26× | ok |
| bg/nbody/2 | 0.034 | 0.136 | 4.00× | 0.132 | 3.88× | ok |
| bg/nbody/3 | 0.031 | 0.115 | 3.71× | 0.111 | 3.58× | ok |
| bg/nbody/6 | 0.037 | 0.161 | 4.35× | 0.168 | 4.54× | ok |
| bg/pidigits/4 | 0.117 | 0.335 | 2.86× | 0.441 | 3.77× | ok |
| bg/pidigits/5 | 0.080 | 0.202 | 2.53× | 0.241 | 3.01× | ok |
| bg/revcomp/1 | 0.088 | 0.272 | 3.09× | 0.297 | 3.38× | ok |
| bg/revcomp/5 | 0.088 | 0.225 | 2.56× | 0.244 | 2.77× | ok |
| bg/spectralnorm/1 | 0.109 | 0.335 | 3.07× | 0.343 | 3.15× | ok |
| box2d | 1.677 | 7.560 | 4.51× | 5.609 | 3.34× | ok |
| fmt | 1.006 | 5.084 | 5.05× | 4.168 | 4.14× | ok |
| hexxagon | 0.276 | 1.027 | 3.72× | 0.999 | 3.62× | ok |
| lambda | 0.117 | 1.062 | 9.08× | 0.499 | 4.26× | ok |
| minisat | 0.150 | 0.910 | 6.07× | 0.663 | 4.42× | ok |
| nlohmann-json | 0.741 | 3.309 | 4.47× | 2.945 | 3.97× | ok |
| pugixml | 0.750 | 5.607 | 7.48× | 3.365 | 4.49× | ok |
| pugixml-tests | 5.301 | 35.200 | 6.64× | 24.032 | 4.53× | ok |
| rapidjson | 0.218 | 1.049 | 4.81× | 0.739 | 3.39× | ok |
| re2 | 2.858 | 17.981 | 6.29× | 9.892 | 3.46× | ok |
| re2-test-re2 | 5.723 | 25.606 | 4.47× | 21.454 | 3.75× | ok |
| re2-test-search | 5.597 | 23.144 | 4.14× | 20.175 | 3.60× | ok |
| tramp3d-v4 | 2.345 | 23.118 | 9.86× | 13.354 | 5.69× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.062 | 0.126 | 2.03× | 0.153 | 2.47× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.096 | 2.82× | 0.101 | 2.97× | ok |
| Adobe-C++/simple_types_constant_folding | 0.035 | 0.101 | 2.89× | 0.106 | 3.03× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.037 | 0.092 | 2.49× | 0.102 | 2.76× | ok |
| Adobe-C++/stepanov_abstraction | 0.031 | 0.074 | 2.39× | 0.084 | 2.71× | ok |
| Adobe-C++/stepanov_vector | 0.054 | 0.119 | 2.20× | 0.186 | 3.44× | ok |
| Bullet | 4.362 | 10.085 | 2.31× | 12.818 | 2.94× | ok |
| CLAMR | 2.256 | 4.710 | 2.09× | 6.503 | 2.88× | ok |
| CoyoteBench/almabench | 0.030 | 0.053 | 1.77× | 0.074 | 2.47× | ok |
| CoyoteBench/fftbench | 0.093 | 0.205 | 2.20× | 0.263 | 2.83× | ok |
| CoyoteBench/huffbench | 0.026 | 0.061 | 2.35× | 0.077 | 2.96× | ok |
| CoyoteBench/lpbench | 0.024 | 0.050 | 2.08× | 0.067 | 2.79× | ok |
| DOE/HACCKernels | 0.095 | 0.208 | 2.19× | 0.277 | 2.92× | ok |
| DOE/HPCCG | 0.677 | 1.227 | 1.81× | 2.018 | 2.98× | ok |
| DOE/PENNANT | 1.318 | 3.082 | 2.34× | 3.642 | 2.76× | ok |
| DOE/miniFE | 0.584 | 1.211 | 2.07× | 1.577 | 2.70× | ok |
| Misc-C++-EH/spirit | 0.326 | 0.795 | 2.44× | 1.257 | 3.86× | ok |
| Misc-C++-Large/ray | 0.091 | 0.197 | 2.16× | 0.276 | 3.03× | ok |
| Misc-C++-Large/sphereflake | 0.092 | 0.177 | 1.92× | 0.279 | 3.03× | ok |
| Misc-C++/bigfib | 0.101 | 0.236 | 2.34× | 0.325 | 3.22× | ok |
| Misc-C++/oopack_v1p8 | 0.026 | 0.064 | 2.46× | 0.084 | 3.23× | ok |
| Misc-C++/stepanov_container | 0.142 | 0.324 | 2.28× | 0.427 | 3.01× | ok |
| Misc-C++/stepanov_v1p2 | 0.026 | 0.060 | 2.31× | 0.072 | 2.77× | ok |
| PAQ8p | 0.039 | 0.104 | 2.67× | 0.116 | 2.97× | ok |
| Prolangs-C++/life | 0.003 | 0.008 | — | 0.020 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.022 | — | 0.027 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.014 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.063 | 0.146 | 2.32× | 0.184 | 2.92× | ok |
| Shootout-C++/ackermann | 0.072 | 0.165 | 2.29× | 0.214 | 2.97× | ok |
| Shootout-C++/ary3 | 0.070 | 0.164 | 2.34× | 0.206 | 2.94× | ok |
| Shootout-C++/fibo | 0.071 | 0.163 | 2.30× | 0.215 | 3.03× | ok |
| Shootout-C++/hash | 0.101 | 0.225 | 2.23× | 0.295 | 2.92× | ok |
| Shootout-C++/hash2 | 0.088 | 0.192 | 2.18× | 0.250 | 2.84× | ok |
| Shootout-C++/heapsort | 0.093 | 0.191 | 2.05× | 0.223 | 2.40× | ok |
| Shootout-C++/lists | 0.068 | 0.158 | 2.32× | 0.234 | 3.44× | ok |
| Shootout-C++/lists1 | 0.078 | 0.172 | 2.21× | 0.215 | 2.76× | ok |
| Shootout-C++/matrix | 0.066 | 0.147 | 2.23× | 0.184 | 2.79× | ok |
| Shootout-C++/methcall | 0.063 | 0.140 | 2.22× | 0.183 | 2.90× | ok |
| Shootout-C++/moments | 0.090 | 0.196 | 2.18× | 0.229 | 2.54× | ok |
| Shootout-C++/random | 0.079 | 0.178 | 2.25× | 0.221 | 2.80× | ok |
| Shootout-C++/sieve | 0.082 | 0.182 | 2.22× | 0.252 | 3.07× | ok |
| SmallPT | 0.024 | 0.049 | 2.04× | 0.070 | 2.92× | ok |
| Stanford/Bubblesort | 0.008 | 0.022 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.009 | 0.022 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.009 | 0.023 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.008 | 0.020 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.157 | 2.38× | 0.186 | 2.82× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.062 | 1.94× | 0.082 | 2.56× | ok |
| bg/fasta/1 | 0.051 | 0.099 | 1.94× | 0.117 | 2.29× | ok |
| bg/fasta/2 | 0.048 | 0.092 | 1.92× | 0.122 | 2.54× | ok |
| bg/fasta/3 | 0.076 | 0.161 | 2.12× | 0.243 | 3.20× | ok |
| bg/fasta/4 | 0.063 | 0.138 | 2.19× | 0.172 | 2.73× | ok |
| bg/fasta/6 | 0.120 | 0.286 | 2.38× | 0.354 | 2.95× | ok |
| bg/mandelbrot/0 | 0.124 | 0.299 | 2.41× | 0.384 | 3.10× | ok |
| bg/mandelbrot/2 | 0.084 | 0.183 | 2.18× | 0.235 | 2.80× | ok |
| bg/mandelbrot/3 | 0.089 | 0.202 | 2.27× | 0.259 | 2.91× | ok |
| bg/mandelbrot/5 | 0.039 | 0.081 | 2.08× | 0.109 | 2.79× | ok |
| bg/mandelbrot/7 | 0.044 | 0.086 | 1.95× | 0.114 | 2.59× | ok |
| bg/mandelbrot/9 | 0.040 | 0.086 | 2.15× | 0.105 | 2.62× | ok |
| bg/nbody/1 | 0.027 | 0.056 | 2.07× | 0.073 | 2.70× | ok |
| bg/nbody/2 | 0.026 | 0.055 | 2.12× | 0.068 | 2.62× | ok |
| bg/nbody/3 | 0.029 | 0.053 | 1.83× | 0.072 | 2.48× | ok |
| bg/nbody/6 | 0.027 | 0.057 | 2.11× | 0.082 | 3.04× | ok |
| bg/pidigits/4 | 0.113 | 0.260 | 2.30× | 0.338 | 2.99× | ok |
| bg/pidigits/5 | 0.080 | 0.163 | 2.04× | 0.205 | 2.56× | ok |
| bg/revcomp/1 | 0.081 | 0.158 | 1.95× | 0.216 | 2.67× | ok |
| bg/revcomp/5 | 0.077 | 0.172 | 2.23× | 0.192 | 2.49× | ok |
| bg/spectralnorm/1 | 0.113 | 0.231 | 2.04× | 0.345 | 3.05× | ok |
| box2d | 1.368 | 2.778 | 2.03× | 3.916 | 2.86× | ok |
| fmt | 0.423 | 1.089 | 2.57× | 1.554 | 3.67× | ok |
| hexxagon | 0.261 | 0.585 | 2.24× | 0.693 | 2.66× | ok |
| lambda | 0.036 | 0.109 | 3.03× | 0.141 | 3.92× | ok |
| minisat | 0.054 | 0.113 | 2.09× | 0.165 | 3.06× | ok |
| nlohmann-json | 0.309 | 0.919 | 2.97× | 1.385 | 4.48× | ok |
| pugixml | 0.210 | 0.514 | 2.45× | 0.616 | 2.93× | ok |
| pugixml-tests | 2.988 | 7.505 | 2.51× | 9.238 | 3.09× | ok |
| rapidjson | 0.084 | 0.231 | 2.75× | 0.260 | 3.10× | ok |
| re2 | 2.790 | 6.526 | 2.34× | 5.515 | 1.98× | ok |
| re2-test-re2 | 4.009 | 9.683 | 2.42× | 12.735 | 3.18× | ok |
| re2-test-search | 3.934 | 8.828 | 2.24× | 12.288 | 3.12× | ok |
| tramp3d-v4 | 0.417 | 2.179 | 5.23× | 1.434 | 3.44× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
