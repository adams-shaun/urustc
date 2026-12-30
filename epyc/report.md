# Public benchmarks: AMD EPYC

Measured compiler: [`b694319b6`](https://github.com/urustc/urustc/commit/b694319b623e849b9a72ef08e038bd536638455e) · [CI run](https://github.com/urustc/urustc/actions/runs/52801906385) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.24× | 78 | 2.70× | 78 |
| Compile CPU, `-O0` | 3.03× | 78 | 2.92× | 78 |
| Compile CPU, `-O3` | 4.15× | 80 | 3.68× | 80 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.21× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.11× | 81 |
| Run CPU, `-O3` | 1.04× | 80 | 1.05× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.932 to 1.081; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.069 | 0.241 | 3.49× | 0.190 | 2.75× | ok |
| Adobe-C++/loop_unroll | 0.053 | 0.503 | 9.49× | 0.165 | 3.11× | ok |
| Adobe-C++/simple_types_constant_folding | 0.059 | 0.597 | 10.12× | 0.207 | 3.51× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.047 | 0.428 | 9.11× | 0.226 | 4.81× | ok |
| Adobe-C++/stepanov_abstraction | 0.044 | 0.171 | 3.89× | 0.116 | 2.64× | ok |
| Adobe-C++/stepanov_vector | 0.072 | 0.270 | 3.75× | 0.218 | 3.03× | ok |
| Bullet | 5.261 | 18.162 | 3.45× | 16.209 | 3.08× | ok |
| CLAMR | 2.455 | 9.100 | 3.71× | 7.515 | 3.06× | ok |
| CoyoteBench/almabench | 0.033 | 0.075 | 2.27× | 0.084 | 2.55× | ok |
| CoyoteBench/fftbench | 0.109 | 0.258 | 2.37× | 0.322 | 2.95× | ok |
| CoyoteBench/huffbench | 0.030 | 0.074 | 2.47× | 0.076 | 2.53× | ok |
| CoyoteBench/lpbench | 0.030 | 0.073 | 2.43× | 0.082 | 2.73× | ok |
| DOE/HACCKernels | 0.119 | 0.282 | 2.37× | 0.313 | 2.63× | ok |
| DOE/HPCCG | 0.722 | 1.625 | 2.25× | 2.133 | 2.95× | ok |
| DOE/PENNANT | 1.519 | 3.805 | 2.50× | 3.996 | 2.63× | ok |
| DOE/miniFE | 0.621 | 1.993 | 3.21× | 1.935 | 3.12× | ok |
| Misc-C++-EH/spirit | 0.465 | 2.451 | 5.27× | 1.728 | 3.72× | ok |
| Misc-C++-Large/ray | 0.109 | 0.282 | 2.59× | 0.320 | 2.94× | ok |
| Misc-C++-Large/sphereflake | 0.095 | 0.239 | 2.52× | 0.287 | 3.02× | ok |
| Misc-C++/bigfib | 0.120 | 0.371 | 3.09× | 0.464 | 3.87× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.090 | 2.90× | 0.092 | 2.97× | ok |
| Misc-C++/stepanov_container | 0.183 | 0.562 | 3.07× | 0.578 | 3.16× | ok |
| Misc-C++/stepanov_v1p2 | 0.032 | 0.121 | 3.78× | 0.091 | 2.84× | ok |
| PAQ8p | 0.064 | 0.436 | 6.81× | 0.219 | 3.42× | ok |
| Prolangs-C++/life | 0.004 | 0.032 | — | 0.032 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.065 | 5.42× | 0.049 | 4.08× | ok |
| Prolangs-C++/primes | 0.007 | 0.027 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.075 | 0.172 | 2.29× | 0.213 | 2.84× | ok |
| Shootout-C++/ackermann | 0.083 | 0.173 | 2.08× | 0.216 | 2.60× | ok |
| Shootout-C++/ary3 | 0.091 | 0.201 | 2.21× | 0.245 | 2.69× | ok |
| Shootout-C++/fibo | 0.076 | 0.165 | 2.17× | 0.206 | 2.71× | ok |
| Shootout-C++/hash | 0.115 | 0.320 | 2.78× | 0.334 | 2.90× | ok |
| Shootout-C++/hash2 | 0.115 | 0.319 | 2.77× | 0.329 | 2.86× | ok |
| Shootout-C++/heapsort | 0.088 | 0.176 | 2.00× | 0.247 | 2.81× | ok |
| Shootout-C++/lists | 0.082 | 0.242 | 2.95× | 0.259 | 3.16× | ok |
| Shootout-C++/lists1 | 0.094 | 0.239 | 2.54× | 0.264 | 2.81× | ok |
| Shootout-C++/matrix | 0.073 | 0.169 | 2.32× | 0.190 | 2.60× | ok |
| Shootout-C++/methcall | 0.071 | 0.191 | 2.69× | 0.185 | 2.61× | ok |
| Shootout-C++/moments | 0.108 | 0.254 | 2.35× | 0.265 | 2.45× | ok |
| Shootout-C++/random | 0.087 | 0.185 | 2.13× | 0.236 | 2.71× | ok |
| Shootout-C++/sieve | 0.090 | 0.223 | 2.48× | 0.289 | 3.21× | ok |
| SmallPT | 0.028 | 0.086 | 3.07× | 0.082 | 2.93× | ok |
| Stanford/Bubblesort | 0.010 | 0.029 | 2.90× | 0.035 | 3.50× | ok |
| Stanford/FloatMM | 0.010 | 0.029 | 2.90× | 0.036 | 3.60× | ok |
| Stanford/Puzzle | 0.011 | 0.039 | 3.55× | 0.037 | 3.36× | ok |
| Stanford/Treesort | 0.009 | 0.032 | — | 0.035 | — | ok |
| bg/binarytrees/2 | 0.073 | 0.143 | 1.96× | 0.204 | 2.79× | ok |
| bg/fannkuchredux/3 | 0.034 | 0.073 | 2.15× | 0.084 | 2.47× | ok |
| bg/fasta/1 | 0.054 | 0.120 | 2.22× | 0.126 | 2.33× | ok |
| bg/fasta/2 | 0.052 | 0.119 | 2.29× | 0.124 | 2.38× | ok |
| bg/fasta/3 | 0.080 | 0.175 | 2.19× | 0.221 | 2.76× | ok |
| bg/fasta/4 | 0.073 | 0.149 | 2.04× | 0.164 | 2.25× | ok |
| bg/fasta/6 | 0.142 | 0.362 | 2.55× | 0.430 | 3.03× | ok |
| bg/mandelbrot/0 | 0.157 | 0.414 | 2.64× | 0.399 | 2.54× | ok |
| bg/mandelbrot/2 | 0.092 | 0.207 | 2.25× | 0.231 | 2.51× | ok |
| bg/mandelbrot/3 | 0.094 | 0.199 | 2.12× | 0.237 | 2.52× | ok |
| bg/mandelbrot/5 | 0.044 | 0.099 | 2.25× | 0.114 | 2.59× | ok |
| bg/mandelbrot/7 | 0.048 | 0.120 | 2.50× | 0.126 | 2.62× | ok |
| bg/mandelbrot/9 | 0.043 | 0.112 | 2.60× | 0.124 | 2.88× | ok |
| bg/nbody/1 | 0.030 | 0.097 | 3.23× | 0.088 | 2.93× | ok |
| bg/nbody/2 | 0.030 | 0.074 | 2.47× | 0.071 | 2.37× | ok |
| bg/nbody/3 | 0.027 | 0.072 | 2.67× | 0.077 | 2.85× | ok |
| bg/nbody/6 | 0.029 | 0.104 | 3.59× | 0.085 | 2.93× | ok |
| bg/pidigits/4 | 0.119 | 0.282 | 2.37× | 0.353 | 2.97× | ok |
| bg/pidigits/5 | 0.076 | 0.163 | 2.14× | 0.205 | 2.70× | ok |
| bg/revcomp/1 | 0.083 | 0.205 | 2.47× | 0.270 | 3.25× | ok |
| bg/revcomp/5 | 0.077 | 0.207 | 2.69× | 0.219 | 2.84× | ok |
| bg/spectralnorm/1 | 0.116 | 0.245 | 2.11× | 0.343 | 2.96× | ok |
| box2d | 1.525 | 4.358 | 2.86× | 4.770 | 3.13× | ok |
| fmt | 0.528 | 2.387 | 4.52× | 1.912 | 3.62× | ok |
| hexxagon | 0.254 | 0.638 | 2.51× | 0.703 | 2.77× | ok |
| lambda | 0.062 | 0.297 | 4.79× | 0.211 | 3.40× | ok |
| minisat | 0.064 | 0.300 | 4.69× | 0.237 | 3.70× | ok |
| nlohmann-json | 0.459 | 1.830 | 3.99× | 1.405 | 3.06× | ok |
| pugixml | 0.243 | 1.349 | 5.55× | 0.885 | 3.64× | ok |
| pugixml-tests | 3.680 | 14.106 | 3.83× | 11.759 | 3.20× | ok |
| rapidjson | 0.118 | 0.438 | 3.71× | 0.352 | 2.98× | ok |
| re2 | 3.528 | 10.076 | 2.86× | 5.920 | 1.68× | ok |
| re2-test-re2 | 4.828 | 14.881 | 3.08× | 15.168 | 3.14× | ok |
| re2-test-search | 4.747 | 14.128 | 2.98× | 12.111 | 2.55× | ok |
| tramp3d-v4 | 0.714 | 8.673 | 12.15× | 2.531 | 3.54× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.116 | 0.897 | 7.73× | 0.468 | 4.03× | ok |
| Adobe-C++/loop_unroll | 0.448 | 4.960 | 11.07× | 4.734 | 10.57× | ok |
| Adobe-C++/simple_types_constant_folding | 0.220 | 2.791 | 12.69× | 2.229 | 10.13× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.201 | 2.246 | 11.17× | 1.869 | 9.30× | ok |
| Adobe-C++/stepanov_abstraction | 0.106 | 0.950 | 8.96× | 0.450 | 4.25× | ok |
| Adobe-C++/stepanov_vector | 0.137 | 1.307 | 9.54× | 0.645 | 4.71× | ok |
| Bullet | 6.422 | 35.375 | 5.51× | 25.560 | 3.98× | ok |
| CLAMR | 4.080 | 23.276 | 5.70× | 18.137 | 4.45× | ok |
| CoyoteBench/almabench | 0.035 | 0.149 | 4.26× | 0.116 | 3.31× | ok |
| CoyoteBench/fftbench | 0.120 | 0.374 | 3.12× | 0.388 | 3.23× | ok |
| CoyoteBench/huffbench | 0.038 | 0.217 | 5.71× | 0.136 | 3.58× | ok |
| CoyoteBench/lpbench | 0.040 | 0.170 | 4.25× | 0.198 | 4.95× | ok |
| DOE/HACCKernels | 0.124 | 0.393 | 3.17× | 0.372 | 3.00× | ok |
| DOE/HPCCG | 0.790 | 2.287 | 2.89× | 2.599 | 3.29× | ok |
| DOE/PENNANT | 1.843 | 6.558 | 3.56× | 5.703 | 3.09× | ok |
| DOE/miniFE | 0.766 | 3.975 | 5.19× | 3.129 | 4.08× | ok |
| Misc-C++-EH/spirit | 0.666 | 3.749 | 5.63× | 3.599 | 5.40× | ok |
| Misc-C++-Large/ray | 0.128 | 0.409 | 3.20× | 0.378 | 2.95× | ok |
| Misc-C++-Large/sphereflake | 0.116 | 0.698 | 6.02× | 0.314 | 2.71× | ok |
| Misc-C++/bigfib | 0.147 | 0.540 | 3.67× | 0.530 | 3.61× | ok |
| Misc-C++/oopack_v1p8 | 0.039 | 0.175 | 4.49× | 0.162 | 4.15× | ok |
| Misc-C++/stepanov_container | 0.222 | 0.936 | 4.22× | 0.898 | 4.05× | ok |
| Misc-C++/stepanov_v1p2 | 0.041 | 0.211 | 5.15× | 0.172 | 4.20× | ok |
| PAQ8p | 0.294 | 3.664 | 12.46× | 1.674 | 5.69× | ok |
| Prolangs-C++/life | 0.010 | 0.107 | 10.70× | 0.068 | 6.80× | ok |
| Prolangs-C++/ocean | 0.023 | 0.206 | 8.96× | 0.124 | 5.39× | ok |
| Prolangs-C++/primes | 0.008 | 0.039 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.081 | 0.199 | 2.46× | 0.224 | 2.77× | ok |
| Shootout-C++/ackermann | 0.082 | 0.217 | 2.65× | 0.237 | 2.89× | ok |
| Shootout-C++/ary3 | 0.153 | 0.238 | 1.56× | 0.263 | 1.72× | ok |
| Shootout-C++/fibo | 0.105 | 0.203 | 1.93× | 0.220 | 2.10× | ok |
| Shootout-C++/hash | 0.123 | 0.396 | 3.22× | 0.423 | 3.44× | ok |
| Shootout-C++/hash2 | 0.135 | 0.452 | 3.35× | 0.505 | 3.74× | ok |
| Shootout-C++/heapsort | 0.090 | 0.252 | 2.80× | 0.255 | 2.83× | ok |
| Shootout-C++/lists | 0.092 | 0.236 | 2.57× | 0.271 | 2.95× | ok |
| Shootout-C++/lists1 | 0.104 | 0.272 | 2.62× | 0.316 | 3.04× | ok |
| Shootout-C++/matrix | 0.078 | 0.184 | 2.36× | 0.306 | 3.92× | ok |
| Shootout-C++/methcall | 0.072 | 0.180 | 2.50× | 0.209 | 2.90× | ok |
| Shootout-C++/moments | 0.110 | 0.309 | 2.81× | 0.368 | 3.35× | ok |
| Shootout-C++/random | 0.087 | 0.203 | 2.33× | 0.247 | 2.84× | ok |
| Shootout-C++/sieve | 0.100 | 0.237 | 2.37× | 0.285 | 2.85× | ok |
| SmallPT | 0.037 | 0.276 | 7.46× | 0.149 | 4.03× | ok |
| Stanford/Bubblesort | 0.012 | 0.053 | 4.42× | 0.048 | 4.00× | ok |
| Stanford/FloatMM | 0.014 | 0.063 | 4.50× | 0.067 | 4.79× | ok |
| Stanford/Puzzle | 0.021 | 0.123 | 5.86× | 0.111 | 5.29× | ok |
| Stanford/Treesort | 0.013 | 0.081 | 6.23× | 0.054 | 4.15× | ok |
| bg/binarytrees/2 | 0.078 | 0.380 | 4.87× | 0.215 | 2.76× | ok |
| bg/fannkuchredux/3 | 0.038 | 0.113 | 2.97× | 0.108 | 2.84× | ok |
| bg/fasta/1 | 0.062 | 0.158 | 2.55× | 0.158 | 2.55× | ok |
| bg/fasta/2 | 0.059 | 0.156 | 2.64× | 0.186 | 3.15× | ok |
| bg/fasta/3 | 0.081 | 0.223 | 2.75× | 0.262 | 3.23× | ok |
| bg/fasta/4 | 0.081 | 0.180 | 2.22× | 0.203 | 2.51× | ok |
| bg/fasta/6 | 0.152 | 0.472 | 3.11× | 0.529 | 3.48× | ok |
| bg/mandelbrot/0 | 0.174 | 0.593 | 3.41× | 0.580 | 3.33× | ok |
| bg/mandelbrot/2 | 0.094 | 0.275 | 2.93× | 0.285 | 3.03× | ok |
| bg/mandelbrot/3 | 0.095 | 0.235 | 2.47× | 0.269 | 2.83× | ok |
| bg/mandelbrot/5 | 0.048 | 0.133 | 2.77× | 0.144 | 3.00× | ok |
| bg/mandelbrot/7 | 0.054 | 0.184 | 3.41× | 0.164 | 3.04× | ok |
| bg/mandelbrot/9 | 0.042 | 0.165 | 3.93× | 0.155 | 3.69× | ok |
| bg/nbody/1 | 0.038 | 0.150 | 3.95× | 0.160 | 4.21× | ok |
| bg/nbody/2 | 0.036 | 0.121 | 3.36× | 0.111 | 3.08× | ok |
| bg/nbody/3 | 0.032 | 0.120 | 3.75× | 0.102 | 3.19× | ok |
| bg/nbody/6 | 0.035 | 0.154 | 4.40× | 0.151 | 4.31× | ok |
| bg/pidigits/4 | 0.124 | 0.316 | 2.55× | 0.387 | 3.12× | ok |
| bg/pidigits/5 | 0.079 | 0.198 | 2.51× | 0.220 | 2.78× | ok |
| bg/revcomp/1 | 0.090 | 0.232 | 2.58× | 0.273 | 3.03× | ok |
| bg/revcomp/5 | 0.087 | 0.225 | 2.59× | 0.252 | 2.90× | ok |
| bg/spectralnorm/1 | 0.123 | 0.337 | 2.74× | 0.391 | 3.18× | ok |
| box2d | 1.881 | 7.334 | 3.90× | 6.409 | 3.41× | ok |
| fmt | 0.956 | 5.173 | 5.41× | 3.698 | 3.87× | ok |
| hexxagon | 0.313 | 1.098 | 3.51× | 0.958 | 3.06× | ok |
| lambda | 0.113 | 1.093 | 9.67× | 0.534 | 4.73× | ok |
| minisat | 0.149 | 0.868 | 5.83× | 0.648 | 4.35× | ok |
| nlohmann-json | 0.642 | 3.273 | 5.10× | 2.868 | 4.47× | ok |
| pugixml | 0.600 | 5.072 | 8.45× | 3.551 | 5.92× | ok |
| pugixml-tests | 5.338 | 33.328 | 6.24× | 23.408 | 4.39× | ok |
| rapidjson | 0.215 | 1.081 | 5.03× | 0.678 | 3.15× | ok |
| re2 | 3.346 | 16.626 | 4.97× | 8.672 | 2.59× | ok |
| re2-test-re2 | 5.881 | 25.875 | 4.40× | 21.610 | 3.67× | ok |
| re2-test-search | 5.795 | 23.851 | 4.12× | 20.000 | 3.45× | ok |
| tramp3d-v4 | 2.171 | 18.330 | 8.44× | 13.082 | 6.03× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.064 | 0.126 | 1.97× | 0.155 | 2.42× | ok |
| Adobe-C++/loop_unroll | 0.037 | 0.092 | 2.49× | 0.100 | 2.70× | ok |
| Adobe-C++/simple_types_constant_folding | 0.042 | 0.098 | 2.33× | 0.105 | 2.50× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.035 | 0.092 | 2.63× | 0.108 | 3.09× | ok |
| Adobe-C++/stepanov_abstraction | 0.037 | 0.072 | 1.95× | 0.087 | 2.35× | ok |
| Adobe-C++/stepanov_vector | 0.066 | 0.124 | 1.88× | 0.180 | 2.73× | ok |
| Bullet | 4.915 | 11.564 | 2.35× | 12.863 | 2.62× | ok |
| CLAMR | 2.256 | 5.151 | 2.28× | 5.870 | 2.60× | ok |
| CoyoteBench/almabench | 0.032 | 0.072 | 2.25× | 0.074 | 2.31× | ok |
| CoyoteBench/fftbench | 0.108 | 0.224 | 2.07× | 0.277 | 2.56× | ok |
| CoyoteBench/huffbench | 0.029 | 0.064 | 2.21× | 0.071 | 2.45× | ok |
| CoyoteBench/lpbench | 0.028 | 0.061 | 2.18× | 0.075 | 2.68× | ok |
| DOE/HACCKernels | 0.116 | 0.254 | 2.19× | 0.295 | 2.54× | ok |
| DOE/HPCCG | 0.700 | 1.389 | 1.98× | 1.903 | 2.72× | ok |
| DOE/PENNANT | 1.426 | 2.854 | 2.00× | 3.576 | 2.51× | ok |
| DOE/miniFE | 0.554 | 1.387 | 2.50× | 1.689 | 3.05× | ok |
| Misc-C++-EH/spirit | 0.361 | 0.859 | 2.38× | 1.057 | 2.93× | ok |
| Misc-C++-Large/ray | 0.107 | 0.234 | 2.19× | 0.296 | 2.77× | ok |
| Misc-C++-Large/sphereflake | 0.087 | 0.212 | 2.44× | 0.259 | 2.98× | ok |
| Misc-C++/bigfib | 0.112 | 0.259 | 2.31× | 0.382 | 3.41× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.074 | 2.39× | 0.081 | 2.61× | ok |
| Misc-C++/stepanov_container | 0.164 | 0.340 | 2.07× | 0.435 | 2.65× | ok |
| Misc-C++/stepanov_v1p2 | 0.030 | 0.063 | 2.10× | 0.076 | 2.53× | ok |
| PAQ8p | 0.044 | 0.124 | 2.82× | 0.121 | 2.75× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.025 | 2.50× | 0.034 | 3.40× | ok |
| Prolangs-C++/primes | 0.006 | 0.019 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.075 | 0.170 | 2.27× | 0.197 | 2.63× | ok |
| Shootout-C++/ackermann | 0.114 | 0.175 | 1.54× | 0.210 | 1.84× | ok |
| Shootout-C++/ary3 | 0.084 | 0.184 | 2.19× | 0.237 | 2.82× | ok |
| Shootout-C++/fibo | 0.076 | 0.171 | 2.25× | 0.198 | 2.61× | ok |
| Shootout-C++/hash | 0.108 | 0.264 | 2.44× | 0.288 | 2.67× | ok |
| Shootout-C++/hash2 | 0.111 | 0.245 | 2.21× | 0.291 | 2.62× | ok |
| Shootout-C++/heapsort | 0.092 | 0.184 | 2.00× | 0.229 | 2.49× | ok |
| Shootout-C++/lists | 0.076 | 0.197 | 2.59× | 0.222 | 2.92× | ok |
| Shootout-C++/lists1 | 0.090 | 0.200 | 2.22× | 0.243 | 2.70× | ok |
| Shootout-C++/matrix | 0.072 | 0.171 | 2.38× | 0.185 | 2.57× | ok |
| Shootout-C++/methcall | 0.067 | 0.153 | 2.28× | 0.184 | 2.75× | ok |
| Shootout-C++/moments | 0.100 | 0.200 | 2.00× | 0.238 | 2.38× | ok |
| Shootout-C++/random | 0.086 | 0.181 | 2.10× | 0.225 | 2.62× | ok |
| Shootout-C++/sieve | 0.084 | 0.198 | 2.36× | 0.240 | 2.86× | ok |
| SmallPT | 0.026 | 0.059 | 2.27× | 0.069 | 2.65× | ok |
| Stanford/Bubblesort | 0.010 | 0.024 | 2.40× | 0.032 | 3.20× | ok |
| Stanford/FloatMM | 0.010 | 0.024 | 2.40× | 0.036 | 3.60× | ok |
| Stanford/Puzzle | 0.010 | 0.029 | 2.90× | 0.033 | 3.30× | ok |
| Stanford/Treesort | 0.009 | 0.026 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.073 | 0.142 | 1.95× | 0.190 | 2.60× | ok |
| bg/fannkuchredux/3 | 0.033 | 0.062 | 1.88× | 0.079 | 2.39× | ok |
| bg/fasta/1 | 0.052 | 0.096 | 1.85× | 0.112 | 2.15× | ok |
| bg/fasta/2 | 0.048 | 0.095 | 1.98× | 0.113 | 2.35× | ok |
| bg/fasta/3 | 0.079 | 0.169 | 2.14× | 0.230 | 2.91× | ok |
| bg/fasta/4 | 0.075 | 0.161 | 2.15× | 0.162 | 2.16× | ok |
| bg/fasta/6 | 0.132 | 0.264 | 2.00× | 0.375 | 2.84× | ok |
| bg/mandelbrot/0 | 0.136 | 0.296 | 2.18× | 0.368 | 2.71× | ok |
| bg/mandelbrot/2 | 0.088 | 0.187 | 2.12× | 0.225 | 2.56× | ok |
| bg/mandelbrot/3 | 0.091 | 0.195 | 2.14× | 0.239 | 2.63× | ok |
| bg/mandelbrot/5 | 0.042 | 0.083 | 1.98× | 0.104 | 2.48× | ok |
| bg/mandelbrot/7 | 0.044 | 0.088 | 2.00× | 0.108 | 2.45× | ok |
| bg/mandelbrot/9 | 0.042 | 0.083 | 1.98× | 0.105 | 2.50× | ok |
| bg/nbody/1 | 0.029 | 0.059 | 2.03× | 0.075 | 2.59× | ok |
| bg/nbody/2 | 0.030 | 0.060 | 2.00× | 0.067 | 2.23× | ok |
| bg/nbody/3 | 0.026 | 0.058 | 2.23× | 0.070 | 2.69× | ok |
| bg/nbody/6 | 0.027 | 0.062 | 2.30× | 0.074 | 2.74× | ok |
| bg/pidigits/4 | 0.118 | 0.258 | 2.19× | 0.319 | 2.70× | ok |
| bg/pidigits/5 | 0.074 | 0.163 | 2.20× | 0.199 | 2.69× | ok |
| bg/revcomp/1 | 0.077 | 0.165 | 2.14× | 0.217 | 2.82× | ok |
| bg/revcomp/5 | 0.073 | 0.175 | 2.40× | 0.193 | 2.64× | ok |
| bg/spectralnorm/1 | 0.114 | 0.216 | 1.89× | 0.331 | 2.90× | ok |
| box2d | 1.421 | 2.860 | 2.01× | 4.088 | 2.88× | ok |
| fmt | 0.418 | 0.950 | 2.27× | 1.511 | 3.61× | ok |
| hexxagon | 0.246 | 0.567 | 2.30× | 0.647 | 2.63× | ok |
| lambda | 0.041 | 0.132 | 3.22× | 0.161 | 3.93× | ok |
| minisat | 0.053 | 0.137 | 2.58× | 0.174 | 3.28× | ok |
| nlohmann-json | 0.364 | 0.848 | 2.33× | 1.187 | 3.26× | ok |
| pugixml | 0.215 | 0.565 | 2.63× | 0.648 | 3.01× | ok |
| pugixml-tests | 3.112 | 7.293 | 2.34× | 8.564 | 2.75× | ok |
| rapidjson | 0.101 | 0.231 | 2.29× | 0.272 | 2.69× | ok |
| re2 | 3.023 | 6.214 | 2.06× | 5.661 | 1.87× | ok |
| re2-test-re2 | 4.374 | 9.373 | 2.14× | 12.045 | 2.75× | ok |
| re2-test-search | 4.271 | 9.797 | 2.29× | 11.859 | 2.78× | ok |
| tramp3d-v4 | 0.451 | 2.414 | 5.35× | 1.542 | 3.42× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
