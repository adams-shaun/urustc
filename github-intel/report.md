# Public benchmarks: Intel (GitHub)

Measured compiler: [`68bc9028a`](https://github.com/urustc/urustc/commit/68bc9028afd923c4b448d6972bd7e06242006911) · [CI run](https://github.com/urustc/urustc/actions/runs/52160933178) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 74 | 2.90× | 74 |
| Compile CPU, `-O0` | 3.19× | 75 | 3.15× | 75 |
| Compile CPU, `-O3` | 4.22× | 79 | 3.76× | 79 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.13× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.24× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.880 to 1.016; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.067 | 0.250 | 3.73× | 0.211 | 3.15× | ok |
| Adobe-C++/loop_unroll | 0.055 | 0.569 | 10.35× | 0.214 | 3.89× | ok |
| Adobe-C++/simple_types_constant_folding | 0.053 | 0.666 | 12.57× | 0.210 | 3.96× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.476 | 10.35× | 0.228 | 4.96× | ok |
| Adobe-C++/stepanov_abstraction | 0.035 | 0.172 | 4.91× | 0.110 | 3.14× | ok |
| Adobe-C++/stepanov_vector | 0.066 | 0.273 | 4.14× | 0.238 | 3.61× | ok |
| Bullet | 4.415 | 16.433 | 3.72× | 15.735 | 3.56× | ok |
| CLAMR | 2.484 | 9.525 | 3.83× | 8.989 | 3.62× | ok |
| CoyoteBench/almabench | 0.026 | 0.075 | 2.88× | 0.079 | 3.04× | ok |
| CoyoteBench/fftbench | 0.099 | 0.236 | 2.38× | 0.290 | 2.93× | ok |
| CoyoteBench/huffbench | 0.027 | 0.072 | 2.67× | 0.075 | 2.78× | ok |
| CoyoteBench/lpbench | 0.025 | 0.064 | 2.56× | 0.070 | 2.80× | ok |
| DOE/HACCKernels | 0.104 | 0.241 | 2.32× | 0.306 | 2.94× | ok |
| DOE/HPCCG | 0.663 | 1.761 | 2.66× | 2.273 | 3.43× | ok |
| DOE/PENNANT | 1.444 | 4.096 | 2.84× | 3.816 | 2.64× | ok |
| DOE/miniFE | 0.591 | 1.905 | 3.22× | 1.869 | 3.16× | ok |
| Misc-C++-EH/spirit | 0.393 | 2.833 | 7.21× | 1.970 | 5.01× | ok |
| Misc-C++-Large/ray | 0.105 | 0.277 | 2.64× | 0.320 | 3.05× | ok |
| Misc-C++-Large/sphereflake | 0.086 | 0.225 | 2.62× | 0.261 | 3.03× | ok |
| Misc-C++/bigfib | 0.124 | 0.354 | 2.85× | 0.401 | 3.23× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.093 | 3.00× | 0.094 | 3.03× | ok |
| Misc-C++/stepanov_container | 0.169 | 0.586 | 3.47× | 0.441 | 2.61× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.105 | 3.62× | 0.087 | 3.00× | ok |
| PAQ8p | 0.064 | 0.444 | 6.94× | 0.208 | 3.25× | ok |
| Prolangs-C++/life | 0.004 | 0.031 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.059 | 5.90× | 0.047 | 4.70× | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.070 | 0.163 | 2.33× | 0.204 | 2.91× | ok |
| Shootout-C++/ackermann | 0.068 | 0.155 | 2.28× | 0.198 | 2.91× | ok |
| Shootout-C++/ary3 | 0.077 | 0.194 | 2.52× | 0.231 | 3.00× | ok |
| Shootout-C++/fibo | 0.065 | 0.145 | 2.23× | 0.315 | 4.85× | ok |
| Shootout-C++/hash | 0.098 | 0.272 | 2.78× | 0.288 | 2.94× | ok |
| Shootout-C++/hash2 | 0.107 | 0.298 | 2.79× | 0.284 | 2.65× | ok |
| Shootout-C++/heapsort | 0.080 | 0.201 | 2.51× | 0.233 | 2.91× | ok |
| Shootout-C++/lists | 0.073 | 0.189 | 2.59× | 0.219 | 3.00× | ok |
| Shootout-C++/lists1 | 0.081 | 0.207 | 2.56× | 0.240 | 2.96× | ok |
| Shootout-C++/matrix | 0.064 | 0.160 | 2.50× | 0.189 | 2.95× | ok |
| Shootout-C++/methcall | 0.067 | 0.142 | 2.12× | 0.189 | 2.82× | ok |
| Shootout-C++/moments | 0.088 | 0.234 | 2.66× | 0.243 | 2.76× | ok |
| Shootout-C++/random | 0.079 | 0.166 | 2.10× | 0.255 | 3.23× | ok |
| Shootout-C++/sieve | 0.087 | 0.216 | 2.48× | 0.253 | 2.91× | ok |
| SmallPT | 0.026 | 0.082 | 3.15× | 0.084 | 3.23× | ok |
| Stanford/Bubblesort | 0.009 | 0.026 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.008 | 0.026 | — | 0.032 | — | ok |
| Stanford/Puzzle | 0.009 | 0.034 | — | 0.034 | — | ok |
| Stanford/Treesort | 0.009 | 0.028 | — | 0.032 | — | ok |
| bg/binarytrees/2 | 0.065 | 0.152 | 2.34× | 0.206 | 3.17× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.068 | 2.19× | 0.080 | 2.58× | ok |
| bg/fasta/1 | 0.049 | 0.118 | 2.41× | 0.125 | 2.55× | ok |
| bg/fasta/2 | 0.050 | 0.125 | 2.50× | 0.151 | 3.02× | ok |
| bg/fasta/3 | 0.074 | 0.169 | 2.28× | 0.214 | 2.89× | ok |
| bg/fasta/4 | 0.070 | 0.147 | 2.10× | 0.173 | 2.47× | ok |
| bg/fasta/6 | 0.128 | 0.360 | 2.81× | 0.429 | 3.35× | ok |
| bg/mandelbrot/0 | 0.149 | 0.412 | 2.77× | 0.422 | 2.83× | ok |
| bg/mandelbrot/2 | 0.074 | 0.202 | 2.73× | 0.320 | 4.32× | ok |
| bg/mandelbrot/3 | 0.103 | 0.183 | 1.78× | 0.258 | 2.50× | ok |
| bg/mandelbrot/5 | 0.047 | 0.101 | 2.15× | 0.114 | 2.43× | ok |
| bg/mandelbrot/7 | 0.044 | 0.122 | 2.77× | 0.130 | 2.95× | ok |
| bg/mandelbrot/9 | 0.043 | 0.105 | 2.44× | 0.111 | 2.58× | ok |
| bg/nbody/1 | 0.028 | 0.092 | 3.29× | 0.081 | 2.89× | ok |
| bg/nbody/2 | 0.025 | 0.066 | 2.64× | 0.075 | 3.00× | ok |
| bg/nbody/3 | 0.023 | 0.067 | 2.91× | 0.074 | 3.22× | ok |
| bg/nbody/6 | 0.028 | 0.091 | 3.25× | 0.088 | 3.14× | ok |
| bg/pidigits/4 | 0.116 | 0.296 | 2.55× | 0.393 | 3.39× | ok |
| bg/pidigits/5 | 0.073 | 0.161 | 2.21× | 0.213 | 2.92× | ok |
| bg/revcomp/1 | 0.091 | 0.210 | 2.31× | 0.224 | 2.46× | ok |
| bg/revcomp/5 | 0.079 | 0.189 | 2.39× | 0.208 | 2.63× | ok |
| bg/spectralnorm/1 | 0.111 | 0.262 | 2.36× | 0.352 | 3.17× | ok |
| box2d | 1.373 | 4.037 | 2.94× | 4.483 | 3.27× | ok |
| fmt | 0.531 | 2.295 | 4.32× | 1.908 | 3.59× | ok |
| hexxagon | 0.221 | 0.539 | 2.44× | 0.704 | 3.19× | ok |
| lambda | 0.044 | 0.300 | 6.82× | 0.178 | 4.05× | ok |
| minisat | 0.058 | 0.258 | 4.45× | 0.204 | 3.52× | ok |
| nlohmann-json | 0.382 | 1.719 | 4.50× | 1.729 | 4.53× | ok |
| pugixml | 0.266 | 1.330 | 5.00× | 0.923 | 3.47× | ok |
| pugixml-tests | 3.234 | 14.608 | 4.52× | 11.137 | 3.44× | ok |
| rapidjson | 0.111 | 0.467 | 4.21× | 0.377 | 3.40× | ok |
| re2 | 2.187 | 10.530 | 4.81× | 6.580 | 3.01× | ok |
| re2-test-re2 | 4.390 | 14.620 | 3.33× | 14.240 | 3.24× | ok |
| re2-test-search | 4.451 | 13.579 | 3.05× | 14.550 | 3.27× | ok |
| tramp3d-v4 | 1.020 | 8.122 | 7.96× | 2.527 | 2.48× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.115 | 0.814 | 7.08× | 0.548 | 4.77× | ok |
| Adobe-C++/loop_unroll | 0.534 | 5.342 | 10.00× | 4.130 | 7.73× | ok |
| Adobe-C++/simple_types_constant_folding | 0.317 | 2.909 | 9.18× | 2.511 | 7.92× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.267 | 2.173 | 8.14× | 1.833 | 6.87× | ok |
| Adobe-C++/stepanov_abstraction | 0.118 | 0.949 | 8.04× | 0.440 | 3.73× | ok |
| Adobe-C++/stepanov_vector | 0.142 | 1.199 | 8.44× | 0.614 | 4.32× | ok |
| Bullet | 6.229 | 37.919 | 6.09× | 25.825 | 4.15× | ok |
| CLAMR | 4.220 | 22.402 | 5.31× | 16.627 | 3.94× | ok |
| CoyoteBench/almabench | 0.033 | 0.170 | 5.15× | 0.128 | 3.88× | ok |
| CoyoteBench/fftbench | 0.116 | 0.399 | 3.44× | 0.399 | 3.44× | ok |
| CoyoteBench/huffbench | 0.035 | 0.203 | 5.80× | 0.140 | 4.00× | ok |
| CoyoteBench/lpbench | 0.034 | 0.159 | 4.68× | 0.171 | 5.03× | ok |
| DOE/HACCKernels | 0.114 | 0.340 | 2.98× | 0.345 | 3.03× | ok |
| DOE/HPCCG | 0.720 | 2.502 | 3.48× | 2.607 | 3.62× | ok |
| DOE/PENNANT | 1.680 | 5.765 | 3.43× | 5.338 | 3.18× | ok |
| DOE/miniFE | 0.820 | 3.929 | 4.79× | 3.625 | 4.42× | ok |
| Misc-C++-EH/spirit | 0.608 | 3.532 | 5.81× | 3.428 | 5.64× | ok |
| Misc-C++-Large/ray | 0.117 | 0.481 | 4.11× | 0.406 | 3.47× | ok |
| Misc-C++-Large/sphereflake | 0.102 | 0.714 | 7.00× | 0.392 | 3.84× | ok |
| Misc-C++/bigfib | 0.152 | 0.553 | 3.64× | 0.534 | 3.51× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.185 | 4.62× | 0.171 | 4.28× | ok |
| Misc-C++/stepanov_container | 0.188 | 0.926 | 4.93× | 0.795 | 4.23× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.212 | 5.30× | 0.178 | 4.45× | ok |
| PAQ8p | 0.327 | 3.788 | 11.58× | 1.563 | 4.78× | ok |
| Prolangs-C++/life | 0.009 | 0.108 | — | 0.066 | — | ok |
| Prolangs-C++/ocean | 0.020 | 0.197 | 9.85× | 0.108 | 5.40× | ok |
| Prolangs-C++/primes | 0.007 | 0.034 | — | 0.035 | — | ok |
| Shootout-C++-EH/except | 0.072 | 0.196 | 2.72× | 0.216 | 3.00× | ok |
| Shootout-C++/ackermann | 0.070 | 0.195 | 2.79× | 0.210 | 3.00× | ok |
| Shootout-C++/ary3 | 0.092 | 0.225 | 2.45× | 0.274 | 2.98× | ok |
| Shootout-C++/fibo | 0.069 | 0.185 | 2.68× | 0.207 | 3.00× | ok |
| Shootout-C++/hash | 0.114 | 0.367 | 3.22× | 0.384 | 3.37× | ok |
| Shootout-C++/hash2 | 0.132 | 0.448 | 3.39× | 0.416 | 3.15× | ok |
| Shootout-C++/heapsort | 0.084 | 0.210 | 2.50× | 0.236 | 2.81× | ok |
| Shootout-C++/lists | 0.078 | 0.217 | 2.78× | 0.241 | 3.09× | ok |
| Shootout-C++/lists1 | 0.090 | 0.248 | 2.76× | 0.278 | 3.09× | ok |
| Shootout-C++/matrix | 0.070 | 0.198 | 2.83× | 0.271 | 3.87× | ok |
| Shootout-C++/methcall | 0.068 | 0.184 | 2.71× | 0.208 | 3.06× | ok |
| Shootout-C++/moments | 0.099 | 0.295 | 2.98× | 0.301 | 3.04× | ok |
| Shootout-C++/random | 0.083 | 0.194 | 2.34× | 0.252 | 3.04× | ok |
| Shootout-C++/sieve | 0.090 | 0.236 | 2.62× | 0.279 | 3.10× | ok |
| SmallPT | 0.039 | 0.280 | 7.18× | 0.162 | 4.15× | ok |
| Stanford/Bubblesort | 0.011 | 0.052 | 4.73× | 0.049 | 4.45× | ok |
| Stanford/FloatMM | 0.013 | 0.065 | 5.00× | 0.069 | 5.31× | ok |
| Stanford/Puzzle | 0.022 | 0.121 | 5.50× | 0.115 | 5.23× | ok |
| Stanford/Treesort | 0.014 | 0.083 | 5.93× | 0.054 | 3.86× | ok |
| bg/binarytrees/2 | 0.069 | 0.407 | 5.90× | 0.224 | 3.25× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.113 | 3.14× | 0.109 | 3.03× | ok |
| bg/fasta/1 | 0.056 | 0.152 | 2.71× | 0.162 | 2.89× | ok |
| bg/fasta/2 | 0.058 | 0.163 | 2.81× | 0.177 | 3.05× | ok |
| bg/fasta/3 | 0.079 | 0.209 | 2.65× | 0.252 | 3.19× | ok |
| bg/fasta/4 | 0.075 | 0.175 | 2.33× | 0.212 | 2.83× | ok |
| bg/fasta/6 | 0.148 | 0.429 | 2.90× | 0.517 | 3.49× | ok |
| bg/mandelbrot/0 | 0.176 | 0.625 | 3.55× | 0.665 | 3.78× | ok |
| bg/mandelbrot/2 | 0.092 | 0.270 | 2.93× | 0.304 | 3.30× | ok |
| bg/mandelbrot/3 | 0.104 | 0.225 | 2.16× | 0.272 | 2.62× | ok |
| bg/mandelbrot/5 | 0.046 | 0.135 | 2.93× | 0.141 | 3.07× | ok |
| bg/mandelbrot/7 | 0.053 | 0.198 | 3.74× | 0.171 | 3.23× | ok |
| bg/mandelbrot/9 | 0.052 | 0.168 | 3.23× | 0.165 | 3.17× | ok |
| bg/nbody/1 | 0.038 | 0.159 | 4.18× | 0.153 | 4.03× | ok |
| bg/nbody/2 | 0.033 | 0.132 | 4.00× | 0.119 | 3.61× | ok |
| bg/nbody/3 | 0.029 | 0.115 | 3.97× | 0.104 | 3.59× | ok |
| bg/nbody/6 | 0.037 | 0.150 | 4.05× | 0.174 | 4.70× | ok |
| bg/pidigits/4 | 0.121 | 0.331 | 2.74× | 0.400 | 3.31× | ok |
| bg/pidigits/5 | 0.084 | 0.194 | 2.31× | 0.237 | 2.82× | ok |
| bg/revcomp/1 | 0.079 | 0.268 | 3.39× | 0.297 | 3.76× | ok |
| bg/revcomp/5 | 0.086 | 0.228 | 2.65× | 0.236 | 2.74× | ok |
| bg/spectralnorm/1 | 0.125 | 0.341 | 2.73× | 0.406 | 3.25× | ok |
| box2d | 1.740 | 6.776 | 3.89× | 5.200 | 2.99× | ok |
| fmt | 0.959 | 5.375 | 5.60× | 3.910 | 4.08× | ok |
| hexxagon | 0.294 | 1.035 | 3.52× | 0.961 | 3.27× | ok |
| lambda | 0.110 | 1.117 | 10.15× | 0.520 | 4.73× | ok |
| minisat | 0.142 | 0.897 | 6.32× | 0.638 | 4.49× | ok |
| nlohmann-json | 0.697 | 3.180 | 4.56× | 2.955 | 4.24× | ok |
| pugixml | 0.682 | 5.422 | 7.95× | 3.620 | 5.31× | ok |
| pugixml-tests | 4.935 | 33.473 | 6.78× | 23.388 | 4.74× | ok |
| rapidjson | 0.218 | 1.148 | 5.27× | 0.726 | 3.33× | ok |
| re2 | 2.884 | 17.207 | 5.97× | 9.844 | 3.41× | ok |
| re2-test-re2 | 5.608 | 25.320 | 4.51× | 20.607 | 3.67× | ok |
| re2-test-search | 5.564 | 22.946 | 4.12× | 20.016 | 3.60× | ok |
| tramp3d-v4 | 2.494 | 17.941 | 7.19× | 13.660 | 5.48× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.062 | 0.133 | 2.15× | 0.183 | 2.95× | ok |
| Adobe-C++/loop_unroll | 0.038 | 0.098 | 2.58× | 0.112 | 2.95× | ok |
| Adobe-C++/simple_types_constant_folding | 0.036 | 0.101 | 2.81× | 0.107 | 2.97× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.093 | 2.74× | 0.118 | 3.47× | ok |
| Adobe-C++/stepanov_abstraction | 0.029 | 0.067 | 2.31× | 0.085 | 2.93× | ok |
| Adobe-C++/stepanov_vector | 0.066 | 0.120 | 1.82× | 0.190 | 2.88× | ok |
| Bullet | 4.080 | 10.690 | 2.62× | 12.972 | 3.18× | ok |
| CLAMR | 2.168 | 4.698 | 2.17× | 7.139 | 3.29× | ok |
| CoyoteBench/almabench | 0.027 | 0.062 | 2.30× | 0.073 | 2.70× | ok |
| CoyoteBench/fftbench | 0.096 | 0.208 | 2.17× | 0.271 | 2.82× | ok |
| CoyoteBench/huffbench | 0.027 | 0.062 | 2.30× | 0.071 | 2.63× | ok |
| CoyoteBench/lpbench | 0.025 | 0.052 | 2.08× | 0.067 | 2.68× | ok |
| DOE/HACCKernels | 0.101 | 0.214 | 2.12× | 0.286 | 2.83× | ok |
| DOE/HPCCG | 0.632 | 1.481 | 2.34× | 2.043 | 3.23× | ok |
| DOE/PENNANT | 1.369 | 3.135 | 2.29× | 3.368 | 2.46× | ok |
| DOE/miniFE | 0.534 | 1.235 | 2.31× | 1.596 | 2.99× | ok |
| Misc-C++-EH/spirit | 0.294 | 0.982 | 3.34× | 1.298 | 4.41× | ok |
| Misc-C++-Large/ray | 0.101 | 0.226 | 2.24× | 0.290 | 2.87× | ok |
| Misc-C++-Large/sphereflake | 0.084 | 0.200 | 2.38× | 0.242 | 2.88× | ok |
| Misc-C++/bigfib | 0.111 | 0.235 | 2.12× | 0.367 | 3.31× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.064 | 2.21× | 0.083 | 2.86× | ok |
| Misc-C++/stepanov_container | 0.147 | 0.333 | 2.27× | 0.372 | 2.53× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.056 | 2.00× | 0.074 | 2.64× | ok |
| PAQ8p | 0.042 | 0.116 | 2.76× | 0.127 | 3.02× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.021 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.020 | — | 0.030 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.014 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.068 | 0.154 | 2.26× | 0.194 | 2.85× | ok |
| Shootout-C++/ackermann | 0.079 | 0.158 | 2.00× | 0.189 | 2.39× | ok |
| Shootout-C++/ary3 | 0.076 | 0.171 | 2.25× | 0.215 | 2.83× | ok |
| Shootout-C++/fibo | 0.066 | 0.147 | 2.23× | 0.196 | 2.97× | ok |
| Shootout-C++/hash | 0.092 | 0.204 | 2.22× | 0.257 | 2.79× | ok |
| Shootout-C++/hash2 | 0.101 | 0.223 | 2.21× | 0.251 | 2.49× | ok |
| Shootout-C++/heapsort | 0.081 | 0.181 | 2.23× | 0.223 | 2.75× | ok |
| Shootout-C++/lists | 0.071 | 0.158 | 2.23× | 0.199 | 2.80× | ok |
| Shootout-C++/lists1 | 0.077 | 0.169 | 2.19× | 0.216 | 2.81× | ok |
| Shootout-C++/matrix | 0.063 | 0.160 | 2.54× | 0.181 | 2.87× | ok |
| Shootout-C++/methcall | 0.067 | 0.140 | 2.09× | 0.181 | 2.70× | ok |
| Shootout-C++/moments | 0.084 | 0.185 | 2.20× | 0.219 | 2.61× | ok |
| Shootout-C++/random | 0.080 | 0.166 | 2.08× | 0.241 | 3.01× | ok |
| Shootout-C++/sieve | 0.084 | 0.177 | 2.11× | 0.231 | 2.75× | ok |
| SmallPT | 0.025 | 0.053 | 2.12× | 0.075 | 3.00× | ok |
| Stanford/Bubblesort | 0.009 | 0.022 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.008 | 0.022 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.009 | 0.023 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.009 | 0.023 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.065 | 0.150 | 2.31× | 0.195 | 3.00× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.057 | 1.90× | 0.076 | 2.53× | ok |
| bg/fasta/1 | 0.046 | 0.093 | 2.02× | 0.114 | 2.48× | ok |
| bg/fasta/2 | 0.047 | 0.099 | 2.11× | 0.123 | 2.62× | ok |
| bg/fasta/3 | 0.073 | 0.157 | 2.15× | 0.204 | 2.79× | ok |
| bg/fasta/4 | 0.070 | 0.143 | 2.04× | 0.197 | 2.81× | ok |
| bg/fasta/6 | 0.116 | 0.257 | 2.22× | 0.377 | 3.25× | ok |
| bg/mandelbrot/0 | 0.133 | 0.279 | 2.10× | 0.469 | 3.53× | ok |
| bg/mandelbrot/2 | 0.075 | 0.179 | 2.39× | 0.271 | 3.61× | ok |
| bg/mandelbrot/3 | 0.101 | 0.175 | 1.73× | 0.248 | 2.46× | ok |
| bg/mandelbrot/5 | 0.047 | 0.083 | 1.77× | 0.105 | 2.23× | ok |
| bg/mandelbrot/7 | 0.042 | 0.085 | 2.02× | 0.115 | 2.74× | ok |
| bg/mandelbrot/9 | 0.040 | 0.076 | 1.90× | 0.104 | 2.60× | ok |
| bg/nbody/1 | 0.027 | 0.054 | 2.00× | 0.069 | 2.56× | ok |
| bg/nbody/2 | 0.025 | 0.055 | 2.20× | 0.070 | 2.80× | ok |
| bg/nbody/3 | 0.023 | 0.054 | 2.35× | 0.070 | 3.04× | ok |
| bg/nbody/6 | 0.026 | 0.052 | 2.00× | 0.075 | 2.88× | ok |
| bg/pidigits/4 | 0.113 | 0.264 | 2.34× | 0.351 | 3.11× | ok |
| bg/pidigits/5 | 0.068 | 0.157 | 2.31× | 0.200 | 2.94× | ok |
| bg/revcomp/1 | 0.088 | 0.168 | 1.91× | 0.202 | 2.30× | ok |
| bg/revcomp/5 | 0.076 | 0.153 | 2.01× | 0.188 | 2.47× | ok |
| bg/spectralnorm/1 | 0.097 | 0.214 | 2.21× | 0.323 | 3.33× | ok |
| box2d | 1.343 | 2.827 | 2.10× | 3.858 | 2.87× | ok |
| fmt | 0.429 | 0.962 | 2.24× | 1.398 | 3.26× | ok |
| hexxagon | 0.218 | 0.483 | 2.22× | 0.666 | 3.06× | ok |
| lambda | 0.035 | 0.121 | 3.46× | 0.131 | 3.74× | ok |
| minisat | 0.047 | 0.112 | 2.38× | 0.150 | 3.19× | ok |
| nlohmann-json | 0.303 | 0.756 | 2.50× | 1.322 | 4.36× | ok |
| pugixml | 0.200 | 0.509 | 2.54× | 0.679 | 3.40× | ok |
| pugixml-tests | 2.707 | 7.265 | 2.68× | 9.154 | 3.38× | ok |
| rapidjson | 0.092 | 0.240 | 2.61× | 0.286 | 3.11× | ok |
| re2 | 2.591 | 6.337 | 2.45× | 5.582 | 2.15× | ok |
| re2-test-re2 | 3.882 | 9.289 | 2.39× | 12.167 | 3.13× | ok |
| re2-test-search | 4.065 | 9.085 | 2.23× | 12.494 | 3.07× | ok |
| tramp3d-v4 | 0.544 | 2.174 | 4.00× | 1.489 | 2.74× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
