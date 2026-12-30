# Public benchmarks: Intel (GitHub)

Measured compiler: [`b694319b6`](https://github.com/urustc/urustc/commit/b694319b623e849b9a72ef08e038bd536638455e) · [CI run](https://github.com/urustc/urustc/actions/runs/52806522475) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.28× | 74 | 2.91× | 74 |
| Compile CPU, `-O0` | 3.20× | 75 | 3.10× | 75 |
| Compile CPU, `-O3` | 4.22× | 79 | 3.71× | 79 |
| Compile peak RSS, `-O0` | 1.35× | 81 | 2.02× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.11× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.926 to 1.033; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.069 | 0.247 | 3.58× | 0.170 | 2.46× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.550 | 11.46× | 0.165 | 3.44× | ok |
| Adobe-C++/simple_types_constant_folding | 0.055 | 0.655 | 11.91× | 0.200 | 3.64× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.049 | 0.463 | 9.45× | 0.186 | 3.80× | ok |
| Adobe-C++/stepanov_abstraction | 0.036 | 0.169 | 4.69× | 0.109 | 3.03× | ok |
| Adobe-C++/stepanov_vector | 0.075 | 0.299 | 3.99× | 0.229 | 3.05× | ok |
| Bullet | 4.404 | 16.591 | 3.77× | 14.691 | 3.34× | ok |
| CLAMR | 2.427 | 8.039 | 3.31× | 8.722 | 3.59× | ok |
| CoyoteBench/almabench | 0.025 | 0.073 | 2.92× | 0.073 | 2.92× | ok |
| CoyoteBench/fftbench | 0.098 | 0.241 | 2.46× | 0.293 | 2.99× | ok |
| CoyoteBench/huffbench | 0.030 | 0.059 | 1.97× | 0.089 | 2.97× | ok |
| CoyoteBench/lpbench | 0.026 | 0.071 | 2.73× | 0.076 | 2.92× | ok |
| DOE/HACCKernels | 0.100 | 0.255 | 2.55× | 0.317 | 3.17× | ok |
| DOE/HPCCG | 0.589 | 1.752 | 2.97× | 1.884 | 3.20× | ok |
| DOE/PENNANT | 1.348 | 3.796 | 2.82× | 3.695 | 2.74× | ok |
| DOE/miniFE | 0.572 | 2.084 | 3.64× | 1.809 | 3.16× | ok |
| Misc-C++-EH/spirit | 0.373 | 2.361 | 6.33× | 1.615 | 4.33× | ok |
| Misc-C++-Large/ray | 0.104 | 0.248 | 2.38× | 0.333 | 3.20× | ok |
| Misc-C++-Large/sphereflake | 0.078 | 0.206 | 2.64× | 0.236 | 3.03× | ok |
| Misc-C++/bigfib | 0.106 | 0.335 | 3.16× | 0.328 | 3.09× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.085 | 3.04× | 0.084 | 3.00× | ok |
| Misc-C++/stepanov_container | 0.137 | 0.516 | 3.77× | 0.448 | 3.27× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.103 | 3.68× | 0.082 | 2.93× | ok |
| PAQ8p | 0.061 | 0.443 | 7.26× | 0.234 | 3.84× | ok |
| Prolangs-C++/life | 0.003 | 0.028 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.061 | 6.10× | 0.039 | 3.90× | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.063 | 0.142 | 2.25× | 0.193 | 3.06× | ok |
| Shootout-C++/ackermann | 0.070 | 0.160 | 2.29× | 0.183 | 2.61× | ok |
| Shootout-C++/ary3 | 0.078 | 0.179 | 2.29× | 0.217 | 2.78× | ok |
| Shootout-C++/fibo | 0.063 | 0.137 | 2.17× | 0.193 | 3.06× | ok |
| Shootout-C++/hash | 0.093 | 0.295 | 3.17× | 0.285 | 3.06× | ok |
| Shootout-C++/hash2 | 0.107 | 0.297 | 2.78× | 0.289 | 2.70× | ok |
| Shootout-C++/heapsort | 0.075 | 0.182 | 2.43× | 0.218 | 2.91× | ok |
| Shootout-C++/lists | 0.070 | 0.187 | 2.67× | 0.211 | 3.01× | ok |
| Shootout-C++/lists1 | 0.078 | 0.207 | 2.65× | 0.237 | 3.04× | ok |
| Shootout-C++/matrix | 0.063 | 0.139 | 2.21× | 0.249 | 3.95× | ok |
| Shootout-C++/methcall | 0.060 | 0.148 | 2.47× | 0.189 | 3.15× | ok |
| Shootout-C++/moments | 0.085 | 0.243 | 2.86× | 0.240 | 2.82× | ok |
| Shootout-C++/random | 0.096 | 0.166 | 1.73× | 0.252 | 2.62× | ok |
| Shootout-C++/sieve | 0.078 | 0.212 | 2.72× | 0.253 | 3.24× | ok |
| SmallPT | 0.025 | 0.082 | 3.28× | 0.078 | 3.12× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.008 | 0.028 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.147 | 2.37× | 0.190 | 3.06× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.065 | 2.17× | 0.077 | 2.57× | ok |
| bg/fasta/1 | 0.047 | 0.114 | 2.43× | 0.126 | 2.68× | ok |
| bg/fasta/2 | 0.049 | 0.129 | 2.63× | 0.117 | 2.39× | ok |
| bg/fasta/3 | 0.075 | 0.177 | 2.36× | 0.222 | 2.96× | ok |
| bg/fasta/4 | 0.075 | 0.141 | 1.88× | 0.159 | 2.12× | ok |
| bg/fasta/6 | 0.145 | 0.403 | 2.78× | 0.423 | 2.92× | ok |
| bg/mandelbrot/0 | 0.138 | 0.451 | 3.27× | 0.442 | 3.20× | ok |
| bg/mandelbrot/2 | 0.084 | 0.228 | 2.71× | 0.269 | 3.20× | ok |
| bg/mandelbrot/3 | 0.088 | 0.189 | 2.15× | 0.253 | 2.88× | ok |
| bg/mandelbrot/5 | 0.044 | 0.100 | 2.27× | 0.110 | 2.50× | ok |
| bg/mandelbrot/7 | 0.045 | 0.116 | 2.58× | 0.128 | 2.84× | ok |
| bg/mandelbrot/9 | 0.042 | 0.111 | 2.64× | 0.108 | 2.57× | ok |
| bg/nbody/1 | 0.027 | 0.097 | 3.59× | 0.089 | 3.30× | ok |
| bg/nbody/2 | 0.024 | 0.064 | 2.67× | 0.072 | 3.00× | ok |
| bg/nbody/3 | 0.026 | 0.066 | 2.54× | 0.075 | 2.88× | ok |
| bg/nbody/6 | 0.027 | 0.095 | 3.52× | 0.087 | 3.22× | ok |
| bg/pidigits/4 | 0.128 | 0.290 | 2.27× | 0.351 | 2.74× | ok |
| bg/pidigits/5 | 0.081 | 0.162 | 2.00× | 0.215 | 2.65× | ok |
| bg/revcomp/1 | 0.082 | 0.214 | 2.61× | 0.283 | 3.45× | ok |
| bg/revcomp/5 | 0.079 | 0.196 | 2.48× | 0.203 | 2.57× | ok |
| bg/spectralnorm/1 | 0.114 | 0.276 | 2.42× | 0.359 | 3.15× | ok |
| box2d | 1.281 | 3.955 | 3.09× | 4.219 | 3.29× | ok |
| fmt | 0.476 | 2.336 | 4.91× | 1.853 | 3.89× | ok |
| hexxagon | 0.252 | 0.566 | 2.25× | 0.729 | 2.89× | ok |
| lambda | 0.048 | 0.296 | 6.17× | 0.236 | 4.92× | ok |
| minisat | 0.060 | 0.261 | 4.35× | 0.223 | 3.72× | ok |
| nlohmann-json | 0.388 | 2.054 | 5.29× | 1.680 | 4.33× | ok |
| pugixml | 0.253 | 1.353 | 5.35× | 0.850 | 3.36× | ok |
| pugixml-tests | 3.126 | 14.627 | 4.68× | 11.826 | 3.78× | ok |
| rapidjson | 0.109 | 0.439 | 4.03× | 0.336 | 3.08× | ok |
| re2 | 2.584 | 10.253 | 3.97× | 6.346 | 2.46× | ok |
| re2-test-re2 | 4.634 | 14.906 | 3.22× | 15.487 | 3.34× | ok |
| re2-test-search | 4.567 | 13.450 | 2.95× | 13.794 | 3.02× | ok |
| tramp3d-v4 | 0.695 | 5.757 | 8.28× | 2.512 | 3.61× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.119 | 0.894 | 7.51× | 0.480 | 4.03× | ok |
| Adobe-C++/loop_unroll | 0.505 | 5.348 | 10.59× | 3.975 | 7.87× | ok |
| Adobe-C++/simple_types_constant_folding | 0.264 | 3.131 | 11.86× | 2.220 | 8.41× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.249 | 2.312 | 9.29× | 1.756 | 7.05× | ok |
| Adobe-C++/stepanov_abstraction | 0.104 | 1.020 | 9.81× | 0.440 | 4.23× | ok |
| Adobe-C++/stepanov_vector | 0.143 | 1.380 | 9.65× | 0.503 | 3.52× | ok |
| Bullet | 5.875 | 36.835 | 6.27× | 28.103 | 4.78× | ok |
| CLAMR | 3.987 | 22.027 | 5.52× | 18.136 | 4.55× | ok |
| CoyoteBench/almabench | 0.034 | 0.166 | 4.88× | 0.120 | 3.53× | ok |
| CoyoteBench/fftbench | 0.116 | 0.402 | 3.47× | 0.412 | 3.55× | ok |
| CoyoteBench/huffbench | 0.039 | 0.197 | 5.05× | 0.121 | 3.10× | ok |
| CoyoteBench/lpbench | 0.036 | 0.170 | 4.72× | 0.179 | 4.97× | ok |
| DOE/HACCKernels | 0.115 | 0.354 | 3.08× | 0.409 | 3.56× | ok |
| DOE/HPCCG | 0.657 | 2.412 | 3.67× | 2.198 | 3.35× | ok |
| DOE/PENNANT | 1.670 | 6.601 | 3.95× | 5.197 | 3.11× | ok |
| DOE/miniFE | 0.797 | 3.903 | 4.90× | 3.012 | 3.78× | ok |
| Misc-C++-EH/spirit | 0.638 | 3.767 | 5.90× | 2.767 | 4.34× | ok |
| Misc-C++-Large/ray | 0.111 | 0.424 | 3.82× | 0.325 | 2.93× | ok |
| Misc-C++-Large/sphereflake | 0.108 | 0.693 | 6.42× | 0.361 | 3.34× | ok |
| Misc-C++/bigfib | 0.133 | 0.493 | 3.71× | 0.447 | 3.36× | ok |
| Misc-C++/oopack_v1p8 | 0.036 | 0.166 | 4.61× | 0.150 | 4.17× | ok |
| Misc-C++/stepanov_container | 0.213 | 0.794 | 3.73× | 0.857 | 4.02× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.219 | 5.76× | 0.191 | 5.03× | ok |
| PAQ8p | 0.336 | 3.812 | 11.35× | 1.654 | 4.92× | ok |
| Prolangs-C++/life | 0.009 | 0.093 | — | 0.060 | — | ok |
| Prolangs-C++/ocean | 0.020 | 0.203 | 10.15× | 0.103 | 5.15× | ok |
| Prolangs-C++/primes | 0.007 | 0.034 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.067 | 0.170 | 2.54× | 0.207 | 3.09× | ok |
| Shootout-C++/ackermann | 0.067 | 0.201 | 3.00× | 0.192 | 2.87× | ok |
| Shootout-C++/ary3 | 0.075 | 0.237 | 3.16× | 0.297 | 3.96× | ok |
| Shootout-C++/fibo | 0.114 | 0.172 | 1.51× | 0.205 | 1.80× | ok |
| Shootout-C++/hash | 0.107 | 0.397 | 3.71× | 0.400 | 3.74× | ok |
| Shootout-C++/hash2 | 0.139 | 0.412 | 2.96× | 0.413 | 2.97× | ok |
| Shootout-C++/heapsort | 0.081 | 0.205 | 2.53× | 0.234 | 2.89× | ok |
| Shootout-C++/lists | 0.094 | 0.216 | 2.30× | 0.249 | 2.65× | ok |
| Shootout-C++/lists1 | 0.087 | 0.247 | 2.84× | 0.280 | 3.22× | ok |
| Shootout-C++/matrix | 0.073 | 0.199 | 2.73× | 0.270 | 3.70× | ok |
| Shootout-C++/methcall | 0.068 | 0.172 | 2.53× | 0.209 | 3.07× | ok |
| Shootout-C++/moments | 0.095 | 0.346 | 3.64× | 0.301 | 3.17× | ok |
| Shootout-C++/random | 0.083 | 0.188 | 2.27× | 0.251 | 3.02× | ok |
| Shootout-C++/sieve | 0.093 | 0.288 | 3.10× | 0.281 | 3.02× | ok |
| SmallPT | 0.039 | 0.275 | 7.05× | 0.152 | 3.90× | ok |
| Stanford/Bubblesort | 0.011 | 0.051 | 4.64× | 0.045 | 4.09× | ok |
| Stanford/FloatMM | 0.012 | 0.060 | 5.00× | 0.068 | 5.67× | ok |
| Stanford/Puzzle | 0.022 | 0.119 | 5.41× | 0.114 | 5.18× | ok |
| Stanford/Treesort | 0.013 | 0.083 | 6.38× | 0.048 | 3.69× | ok |
| bg/binarytrees/2 | 0.067 | 0.389 | 5.81× | 0.207 | 3.09× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.111 | 3.08× | 0.107 | 2.97× | ok |
| bg/fasta/1 | 0.054 | 0.150 | 2.78× | 0.180 | 3.33× | ok |
| bg/fasta/2 | 0.054 | 0.150 | 2.78× | 0.206 | 3.81× | ok |
| bg/fasta/3 | 0.081 | 0.220 | 2.72× | 0.251 | 3.10× | ok |
| bg/fasta/4 | 0.068 | 0.171 | 2.51× | 0.217 | 3.19× | ok |
| bg/fasta/6 | 0.146 | 0.427 | 2.92× | 0.488 | 3.34× | ok |
| bg/mandelbrot/0 | 0.174 | 0.626 | 3.60× | 0.633 | 3.64× | ok |
| bg/mandelbrot/2 | 0.091 | 0.247 | 2.71× | 0.320 | 3.52× | ok |
| bg/mandelbrot/3 | 0.092 | 0.247 | 2.68× | 0.276 | 3.00× | ok |
| bg/mandelbrot/5 | 0.053 | 0.136 | 2.57× | 0.150 | 2.83× | ok |
| bg/mandelbrot/7 | 0.055 | 0.179 | 3.25× | 0.170 | 3.09× | ok |
| bg/mandelbrot/9 | 0.054 | 0.183 | 3.39× | 0.161 | 2.98× | ok |
| bg/nbody/1 | 0.037 | 0.155 | 4.19× | 0.158 | 4.27× | ok |
| bg/nbody/2 | 0.033 | 0.121 | 3.67× | 0.119 | 3.61× | ok |
| bg/nbody/3 | 0.035 | 0.118 | 3.37× | 0.105 | 3.00× | ok |
| bg/nbody/6 | 0.037 | 0.157 | 4.24× | 0.184 | 4.97× | ok |
| bg/pidigits/4 | 0.132 | 0.324 | 2.45× | 0.487 | 3.69× | ok |
| bg/pidigits/5 | 0.083 | 0.194 | 2.34× | 0.235 | 2.83× | ok |
| bg/revcomp/1 | 0.088 | 0.250 | 2.84× | 0.329 | 3.74× | ok |
| bg/revcomp/5 | 0.082 | 0.226 | 2.76× | 0.236 | 2.88× | ok |
| bg/spectralnorm/1 | 0.127 | 0.354 | 2.79× | 0.393 | 3.09× | ok |
| box2d | 1.656 | 7.113 | 4.30× | 6.564 | 3.96× | ok |
| fmt | 0.999 | 5.289 | 5.29× | 3.964 | 3.97× | ok |
| hexxagon | 0.292 | 1.053 | 3.61× | 0.993 | 3.40× | ok |
| lambda | 0.127 | 1.127 | 8.87× | 0.497 | 3.91× | ok |
| minisat | 0.145 | 0.922 | 6.36× | 0.653 | 4.50× | ok |
| nlohmann-json | 0.716 | 3.287 | 4.59× | 2.824 | 3.94× | ok |
| pugixml | 0.690 | 5.778 | 8.37× | 3.280 | 4.75× | ok |
| pugixml-tests | 4.873 | 32.886 | 6.75× | 23.758 | 4.88× | ok |
| rapidjson | 0.203 | 1.121 | 5.52× | 0.707 | 3.48× | ok |
| re2 | 2.824 | 17.167 | 6.08× | 9.627 | 3.41× | ok |
| re2-test-re2 | 5.764 | 25.737 | 4.47× | 22.269 | 3.86× | ok |
| re2-test-search | 5.942 | 23.595 | 3.97× | 21.184 | 3.57× | ok |
| tramp3d-v4 | 2.919 | 17.739 | 6.08× | 13.353 | 4.57× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.058 | 0.132 | 2.28× | 0.148 | 2.55× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.097 | 2.85× | 0.098 | 2.88× | ok |
| Adobe-C++/simple_types_constant_folding | 0.039 | 0.100 | 2.56× | 0.103 | 2.64× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.037 | 0.091 | 2.46× | 0.099 | 2.68× | ok |
| Adobe-C++/stepanov_abstraction | 0.031 | 0.065 | 2.10× | 0.087 | 2.81× | ok |
| Adobe-C++/stepanov_vector | 0.060 | 0.132 | 2.20× | 0.183 | 3.05× | ok |
| Bullet | 4.237 | 9.392 | 2.22× | 11.949 | 2.82× | ok |
| CLAMR | 1.945 | 4.295 | 2.21× | 5.510 | 2.83× | ok |
| CoyoteBench/almabench | 0.025 | 0.060 | 2.40× | 0.070 | 2.80× | ok |
| CoyoteBench/fftbench | 0.096 | 0.214 | 2.23× | 0.275 | 2.86× | ok |
| CoyoteBench/huffbench | 0.029 | 0.052 | 1.79× | 0.084 | 2.90× | ok |
| CoyoteBench/lpbench | 0.022 | 0.055 | 2.50× | 0.071 | 3.23× | ok |
| DOE/HACCKernels | 0.098 | 0.227 | 2.32× | 0.298 | 3.04× | ok |
| DOE/HPCCG | 0.581 | 1.538 | 2.65× | 1.745 | 3.00× | ok |
| DOE/PENNANT | 1.328 | 2.750 | 2.07× | 3.297 | 2.48× | ok |
| DOE/miniFE | 0.522 | 1.340 | 2.57× | 1.552 | 2.97× | ok |
| Misc-C++-EH/spirit | 0.311 | 0.821 | 2.64× | 1.046 | 3.36× | ok |
| Misc-C++-Large/ray | 0.101 | 0.198 | 1.96× | 0.308 | 3.05× | ok |
| Misc-C++-Large/sphereflake | 0.076 | 0.181 | 2.38× | 0.234 | 3.08× | ok |
| Misc-C++/bigfib | 0.096 | 0.224 | 2.33× | 0.286 | 2.98× | ok |
| Misc-C++/oopack_v1p8 | 0.027 | 0.056 | 2.07× | 0.075 | 2.78× | ok |
| Misc-C++/stepanov_container | 0.124 | 0.311 | 2.51× | 0.380 | 3.06× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.054 | 2.00× | 0.071 | 2.63× | ok |
| PAQ8p | 0.043 | 0.114 | 2.65× | 0.134 | 3.12× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.020 | — | 0.028 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.014 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.063 | 0.139 | 2.21× | 0.184 | 2.92× | ok |
| Shootout-C++/ackermann | 0.069 | 0.163 | 2.36× | 0.220 | 3.19× | ok |
| Shootout-C++/ary3 | 0.076 | 0.164 | 2.16× | 0.212 | 2.79× | ok |
| Shootout-C++/fibo | 0.064 | 0.139 | 2.17× | 0.187 | 2.92× | ok |
| Shootout-C++/hash | 0.087 | 0.222 | 2.55× | 0.256 | 2.94× | ok |
| Shootout-C++/hash2 | 0.100 | 0.222 | 2.22× | 0.261 | 2.61× | ok |
| Shootout-C++/heapsort | 0.078 | 0.180 | 2.31× | 0.211 | 2.71× | ok |
| Shootout-C++/lists | 0.070 | 0.157 | 2.24× | 0.194 | 2.77× | ok |
| Shootout-C++/lists1 | 0.078 | 0.169 | 2.17× | 0.217 | 2.78× | ok |
| Shootout-C++/matrix | 0.065 | 0.138 | 2.12× | 0.202 | 3.11× | ok |
| Shootout-C++/methcall | 0.061 | 0.157 | 2.57× | 0.182 | 2.98× | ok |
| Shootout-C++/moments | 0.083 | 0.192 | 2.31× | 0.219 | 2.64× | ok |
| Shootout-C++/random | 0.085 | 0.170 | 2.00× | 0.270 | 3.18× | ok |
| Shootout-C++/sieve | 0.076 | 0.212 | 2.79× | 0.234 | 3.08× | ok |
| SmallPT | 0.024 | 0.053 | 2.21× | 0.072 | 3.00× | ok |
| Stanford/Bubblesort | 0.009 | 0.022 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.008 | 0.021 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.009 | 0.023 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.009 | 0.022 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.063 | 0.142 | 2.25× | 0.185 | 2.94× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.057 | 1.90× | 0.076 | 2.53× | ok |
| bg/fasta/1 | 0.046 | 0.090 | 1.96× | 0.137 | 2.98× | ok |
| bg/fasta/2 | 0.047 | 0.093 | 1.98× | 0.107 | 2.28× | ok |
| bg/fasta/3 | 0.073 | 0.167 | 2.29× | 0.213 | 2.92× | ok |
| bg/fasta/4 | 0.079 | 0.135 | 1.71× | 0.155 | 1.96× | ok |
| bg/fasta/6 | 0.115 | 0.280 | 2.43× | 0.368 | 3.20× | ok |
| bg/mandelbrot/0 | 0.125 | 0.311 | 2.49× | 0.372 | 2.98× | ok |
| bg/mandelbrot/2 | 0.082 | 0.205 | 2.50× | 0.250 | 3.05× | ok |
| bg/mandelbrot/3 | 0.088 | 0.173 | 1.97× | 0.252 | 2.86× | ok |
| bg/mandelbrot/5 | 0.042 | 0.081 | 1.93× | 0.102 | 2.43× | ok |
| bg/mandelbrot/7 | 0.043 | 0.084 | 1.95× | 0.114 | 2.65× | ok |
| bg/mandelbrot/9 | 0.037 | 0.080 | 2.16× | 0.097 | 2.62× | ok |
| bg/nbody/1 | 0.026 | 0.062 | 2.38× | 0.079 | 3.04× | ok |
| bg/nbody/2 | 0.025 | 0.054 | 2.16× | 0.069 | 2.76× | ok |
| bg/nbody/3 | 0.023 | 0.054 | 2.35× | 0.071 | 3.09× | ok |
| bg/nbody/6 | 0.026 | 0.055 | 2.12× | 0.074 | 2.85× | ok |
| bg/pidigits/4 | 0.112 | 0.252 | 2.25× | 0.328 | 2.93× | ok |
| bg/pidigits/5 | 0.074 | 0.159 | 2.15× | 0.202 | 2.73× | ok |
| bg/revcomp/1 | 0.078 | 0.186 | 2.38× | 0.260 | 3.33× | ok |
| bg/revcomp/5 | 0.072 | 0.166 | 2.31× | 0.184 | 2.56× | ok |
| bg/spectralnorm/1 | 0.115 | 0.221 | 1.92× | 0.332 | 2.89× | ok |
| box2d | 1.338 | 2.682 | 2.00× | 3.777 | 2.82× | ok |
| fmt | 0.385 | 0.973 | 2.53× | 1.554 | 4.04× | ok |
| hexxagon | 0.248 | 0.482 | 1.94× | 0.671 | 2.71× | ok |
| lambda | 0.039 | 0.119 | 3.05× | 0.169 | 4.33× | ok |
| minisat | 0.051 | 0.114 | 2.24× | 0.158 | 3.10× | ok |
| nlohmann-json | 0.300 | 0.929 | 3.10× | 1.324 | 4.41× | ok |
| pugixml | 0.206 | 0.516 | 2.50× | 0.674 | 3.27× | ok |
| pugixml-tests | 2.644 | 7.189 | 2.72× | 8.654 | 3.27× | ok |
| rapidjson | 0.084 | 0.228 | 2.71× | 0.255 | 3.04× | ok |
| re2 | 2.735 | 5.820 | 2.13× | 5.394 | 1.97× | ok |
| re2-test-re2 | 4.171 | 9.515 | 2.28× | 12.970 | 3.11× | ok |
| re2-test-search | 3.513 | 9.113 | 2.59× | 13.228 | 3.77× | ok |
| tramp3d-v4 | 0.580 | 1.516 | 2.61× | 1.425 | 2.46× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
