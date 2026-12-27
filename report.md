# Public benchmarks: AMD EPYC

Measured compiler: [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) · [CI run](https://github.com/urustc/urustc/actions/runs/52022797653) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.16× | 79 | 2.89× | 79 |
| Compile CPU, `-O0` | 2.93× | 79 | 3.07× | 79 |
| Compile CPU, `-O3` | 4.06× | 80 | 3.68× | 80 |
| Compile peak RSS, `-O0` | 1.43× | 81 | 2.30× | 81 |
| Compile peak RSS, `-O3` | 1.70× | 81 | 2.42× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.941 to 1.042; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.088 | 0.298 | 3.39× | 0.287 | 3.26× | ok |
| Adobe-C++/loop_unroll | 0.058 | 0.607 | 10.47× | 0.240 | 4.14× | ok |
| Adobe-C++/simple_types_constant_folding | 0.069 | 0.730 | 10.58× | 0.293 | 4.25× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.060 | 0.520 | 8.67× | 0.234 | 3.90× | ok |
| Adobe-C++/stepanov_abstraction | 0.053 | 0.207 | 3.91× | 0.181 | 3.42× | ok |
| Adobe-C++/stepanov_vector | 0.096 | 0.350 | 3.65× | 0.306 | 3.19× | ok |
| Bullet | 5.959 | 20.929 | 3.51× | 19.020 | 3.19× | ok |
| CLAMR | 2.883 | 10.403 | 3.61× | 9.437 | 3.27× | ok |
| CoyoteBench/almabench | 0.036 | 0.096 | 2.67× | 0.093 | 2.58× | ok |
| CoyoteBench/fftbench | 0.124 | 0.288 | 2.32× | 0.449 | 3.62× | ok |
| CoyoteBench/huffbench | 0.034 | 0.081 | 2.38× | 0.126 | 3.71× | ok |
| CoyoteBench/lpbench | 0.036 | 0.090 | 2.50× | 0.093 | 2.58× | ok |
| DOE/HACCKernels | 0.133 | 0.312 | 2.35× | 0.395 | 2.97× | ok |
| DOE/HPCCG | 0.790 | 1.869 | 2.37× | 2.388 | 3.02× | ok |
| DOE/PENNANT | 2.118 | 4.413 | 2.08× | 5.095 | 2.41× | ok |
| DOE/miniFE | 0.749 | 2.264 | 3.02× | 2.848 | 3.80× | ok |
| Misc-C++-EH/spirit | 0.529 | 2.921 | 5.52× | 2.054 | 3.88× | ok |
| Misc-C++-Large/ray | 0.124 | 0.331 | 2.67× | 0.351 | 2.83× | ok |
| Misc-C++-Large/sphereflake | 0.110 | 0.248 | 2.25× | 0.291 | 2.65× | ok |
| Misc-C++/bigfib | 0.139 | 0.412 | 2.96× | 0.426 | 3.06× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.100 | 2.50× | 0.115 | 2.88× | ok |
| Misc-C++/stepanov_container | 0.202 | 0.668 | 3.31× | 0.691 | 3.42× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.135 | 3.38× | 0.117 | 2.92× | ok |
| PAQ8p | 0.087 | 0.532 | 6.11× | 0.293 | 3.37× | ok |
| Prolangs-C++/life | 0.005 | 0.036 | — | 0.034 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.077 | 5.13× | 0.063 | 4.20× | ok |
| Prolangs-C++/primes | 0.007 | 0.028 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.196 | 2.15× | 0.335 | 3.68× | ok |
| Shootout-C++/ackermann | 0.103 | 0.196 | 1.90× | 0.266 | 2.58× | ok |
| Shootout-C++/ary3 | 0.100 | 0.228 | 2.28× | 0.295 | 2.95× | ok |
| Shootout-C++/fibo | 0.120 | 0.211 | 1.76× | 0.261 | 2.18× | ok |
| Shootout-C++/hash | 0.132 | 0.387 | 2.93× | 0.387 | 2.93× | ok |
| Shootout-C++/hash2 | 0.143 | 0.365 | 2.55× | 0.370 | 2.59× | ok |
| Shootout-C++/heapsort | 0.107 | 0.209 | 1.95× | 0.308 | 2.88× | ok |
| Shootout-C++/lists | 0.097 | 0.219 | 2.26× | 0.290 | 2.99× | ok |
| Shootout-C++/lists1 | 0.108 | 0.255 | 2.36× | 0.308 | 2.85× | ok |
| Shootout-C++/matrix | 0.083 | 0.189 | 2.28× | 0.261 | 3.14× | ok |
| Shootout-C++/methcall | 0.086 | 0.200 | 2.33× | 0.252 | 2.93× | ok |
| Shootout-C++/moments | 0.126 | 0.332 | 2.63× | 0.378 | 3.00× | ok |
| Shootout-C++/random | 0.104 | 0.211 | 2.03× | 0.290 | 2.79× | ok |
| Shootout-C++/sieve | 0.105 | 0.276 | 2.63× | 0.332 | 3.16× | ok |
| SmallPT | 0.037 | 0.104 | 2.81× | 0.104 | 2.81× | ok |
| Stanford/Bubblesort | 0.012 | 0.034 | 2.83× | 0.039 | 3.25× | ok |
| Stanford/FloatMM | 0.011 | 0.035 | 3.18× | 0.038 | 3.45× | ok |
| Stanford/Puzzle | 0.012 | 0.040 | 3.33× | 0.043 | 3.58× | ok |
| Stanford/Treesort | 0.012 | 0.039 | 3.25× | 0.040 | 3.33× | ok |
| bg/binarytrees/2 | 0.091 | 0.196 | 2.15× | 0.262 | 2.88× | ok |
| bg/fannkuchredux/3 | 0.046 | 0.096 | 2.09× | 0.112 | 2.43× | ok |
| bg/fasta/1 | 0.066 | 0.158 | 2.39× | 0.164 | 2.48× | ok |
| bg/fasta/2 | 0.067 | 0.143 | 2.13× | 0.166 | 2.48× | ok |
| bg/fasta/3 | 0.100 | 0.217 | 2.17× | 0.283 | 2.83× | ok |
| bg/fasta/4 | 0.097 | 0.179 | 1.85× | 0.315 | 3.25× | ok |
| bg/fasta/6 | 0.166 | 0.454 | 2.73× | 0.564 | 3.40× | ok |
| bg/mandelbrot/0 | 0.186 | 0.529 | 2.84× | 0.555 | 2.98× | ok |
| bg/mandelbrot/2 | 0.111 | 0.273 | 2.46× | 0.364 | 3.28× | ok |
| bg/mandelbrot/3 | 0.117 | 0.242 | 2.07× | 0.321 | 2.74× | ok |
| bg/mandelbrot/5 | 0.066 | 0.135 | 2.05× | 0.149 | 2.26× | ok |
| bg/mandelbrot/7 | 0.067 | 0.151 | 2.25× | 0.157 | 2.34× | ok |
| bg/mandelbrot/9 | 0.050 | 0.142 | 2.84× | 0.140 | 2.80× | ok |
| bg/nbody/1 | 0.035 | 0.117 | 3.34× | 0.110 | 3.14× | ok |
| bg/nbody/2 | 0.033 | 0.078 | 2.36× | 0.089 | 2.70× | ok |
| bg/nbody/3 | 0.032 | 0.085 | 2.66× | 0.097 | 3.03× | ok |
| bg/nbody/6 | 0.034 | 0.120 | 3.53× | 0.122 | 3.59× | ok |
| bg/pidigits/4 | 0.150 | 0.363 | 2.42× | 0.444 | 2.96× | ok |
| bg/pidigits/5 | 0.090 | 0.192 | 2.13× | 0.304 | 3.38× | ok |
| bg/revcomp/1 | 0.104 | 0.255 | 2.45× | 0.321 | 3.09× | ok |
| bg/revcomp/5 | 0.103 | 0.230 | 2.23× | 0.322 | 3.13× | ok |
| bg/spectralnorm/1 | 0.131 | 0.296 | 2.26× | 0.373 | 2.85× | ok |
| box2d | 1.851 | 5.115 | 2.76× | 6.878 | 3.72× | ok |
| fmt | 0.619 | 2.491 | 4.02× | 2.296 | 3.71× | ok |
| hexxagon | 0.362 | 0.781 | 2.16× | 1.019 | 2.81× | ok |
| lambda | 0.075 | 0.351 | 4.68× | 0.280 | 3.73× | ok |
| minisat | 0.081 | 0.367 | 4.53× | 0.316 | 3.90× | ok |
| nlohmann-json | 0.562 | 2.052 | 3.65× | 2.213 | 3.94× | ok |
| pugixml | 0.374 | 1.316 | 3.52× | 1.097 | 2.93× | ok |
| pugixml-tests | 4.837 | 17.782 | 3.68× | 16.072 | 3.32× | ok |
| rapidjson | 0.181 | 0.548 | 3.03× | 0.477 | 2.64× | ok |
| re2 | 3.748 | 11.930 | 3.18× | 8.438 | 2.25× | ok |
| re2-test-re2 | 6.097 | 18.261 | 3.00× | 19.740 | 3.24× | ok |
| re2-test-search | 6.338 | 16.918 | 2.67× | 13.709 | 2.16× | ok |
| tramp3d-v4 | 0.866 | 9.669 | 11.17× | 3.153 | 3.64× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.134 | 0.979 | 7.31× | 0.559 | 4.17× | ok |
| Adobe-C++/loop_unroll | 0.594 | 6.144 | 10.34× | 5.111 | 8.60× | ok |
| Adobe-C++/simple_types_constant_folding | 0.290 | 3.048 | 10.51× | 2.505 | 8.64× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.233 | 2.455 | 10.54× | 2.114 | 9.07× | ok |
| Adobe-C++/stepanov_abstraction | 0.135 | 1.230 | 9.11× | 0.613 | 4.54× | ok |
| Adobe-C++/stepanov_vector | 0.176 | 1.558 | 8.85× | 0.700 | 3.98× | ok |
| Bullet | 7.874 | 41.047 | 5.21× | 29.797 | 3.78× | ok |
| CLAMR | 4.801 | 26.433 | 5.51× | 20.418 | 4.25× | ok |
| CoyoteBench/almabench | 0.040 | 0.187 | 4.67× | 0.132 | 3.30× | ok |
| CoyoteBench/fftbench | 0.164 | 0.460 | 2.80× | 0.526 | 3.21× | ok |
| CoyoteBench/huffbench | 0.048 | 0.253 | 5.27× | 0.154 | 3.21× | ok |
| CoyoteBench/lpbench | 0.044 | 0.193 | 4.39× | 0.199 | 4.52× | ok |
| DOE/HACCKernels | 0.148 | 0.429 | 2.90× | 0.450 | 3.04× | ok |
| DOE/HPCCG | 0.848 | 2.620 | 3.09× | 2.765 | 3.26× | ok |
| DOE/PENNANT | 2.098 | 7.025 | 3.35× | 7.055 | 3.36× | ok |
| DOE/miniFE | 1.046 | 4.380 | 4.19× | 3.763 | 3.60× | ok |
| Misc-C++-EH/spirit | 0.739 | 4.427 | 5.99× | 4.036 | 5.46× | ok |
| Misc-C++-Large/ray | 0.146 | 0.503 | 3.45× | 0.466 | 3.19× | ok |
| Misc-C++-Large/sphereflake | 0.128 | 0.823 | 6.43× | 0.427 | 3.34× | ok |
| Misc-C++/bigfib | 0.172 | 0.580 | 3.37× | 0.565 | 3.28× | ok |
| Misc-C++/oopack_v1p8 | 0.047 | 0.185 | 3.94× | 0.190 | 4.04× | ok |
| Misc-C++/stepanov_container | 0.283 | 1.043 | 3.69× | 1.124 | 3.97× | ok |
| Misc-C++/stepanov_v1p2 | 0.050 | 0.248 | 4.96× | 0.234 | 4.68× | ok |
| PAQ8p | 0.358 | 4.542 | 12.69× | 1.929 | 5.39× | ok |
| Prolangs-C++/life | 0.012 | 0.113 | 9.42× | 0.076 | 6.33× | ok |
| Prolangs-C++/ocean | 0.027 | 0.237 | 8.78× | 0.141 | 5.22× | ok |
| Prolangs-C++/primes | 0.009 | 0.040 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.093 | 0.227 | 2.44× | 0.345 | 3.71× | ok |
| Shootout-C++/ackermann | 0.098 | 0.247 | 2.52× | 0.340 | 3.47× | ok |
| Shootout-C++/ary3 | 0.108 | 0.274 | 2.54× | 0.302 | 2.80× | ok |
| Shootout-C++/fibo | 0.093 | 0.271 | 2.91× | 0.341 | 3.67× | ok |
| Shootout-C++/hash | 0.168 | 0.512 | 3.05× | 0.459 | 2.73× | ok |
| Shootout-C++/hash2 | 0.150 | 0.499 | 3.33× | 0.512 | 3.41× | ok |
| Shootout-C++/heapsort | 0.110 | 0.258 | 2.35× | 0.309 | 2.81× | ok |
| Shootout-C++/lists | 0.105 | 0.279 | 2.66× | 0.314 | 2.99× | ok |
| Shootout-C++/lists1 | 0.113 | 0.297 | 2.63× | 0.350 | 3.10× | ok |
| Shootout-C++/matrix | 0.097 | 0.245 | 2.53× | 0.374 | 3.86× | ok |
| Shootout-C++/methcall | 0.083 | 0.255 | 3.07× | 0.267 | 3.22× | ok |
| Shootout-C++/moments | 0.138 | 0.391 | 2.83× | 0.375 | 2.72× | ok |
| Shootout-C++/random | 0.109 | 0.240 | 2.20× | 0.303 | 2.78× | ok |
| Shootout-C++/sieve | 0.107 | 0.292 | 2.73× | 0.365 | 3.41× | ok |
| SmallPT | 0.047 | 0.340 | 7.23× | 0.191 | 4.06× | ok |
| Stanford/Bubblesort | 0.014 | 0.063 | 4.50× | 0.056 | 4.00× | ok |
| Stanford/FloatMM | 0.015 | 0.070 | 4.67× | 0.073 | 4.87× | ok |
| Stanford/Puzzle | 0.025 | 0.130 | 5.20× | 0.131 | 5.24× | ok |
| Stanford/Treesort | 0.019 | 0.097 | 5.11× | 0.067 | 3.53× | ok |
| bg/binarytrees/2 | 0.096 | 0.502 | 5.23× | 0.278 | 2.90× | ok |
| bg/fannkuchredux/3 | 0.049 | 0.142 | 2.90× | 0.142 | 2.90× | ok |
| bg/fasta/1 | 0.072 | 0.181 | 2.51× | 0.202 | 2.81× | ok |
| bg/fasta/2 | 0.073 | 0.186 | 2.55× | 0.203 | 2.78× | ok |
| bg/fasta/3 | 0.107 | 0.279 | 2.61× | 0.320 | 2.99× | ok |
| bg/fasta/4 | 0.096 | 0.218 | 2.27× | 0.272 | 2.83× | ok |
| bg/fasta/6 | 0.186 | 0.564 | 3.03× | 0.667 | 3.59× | ok |
| bg/mandelbrot/0 | 0.226 | 0.745 | 3.30× | 0.746 | 3.30× | ok |
| bg/mandelbrot/2 | 0.117 | 0.334 | 2.85× | 0.398 | 3.40× | ok |
| bg/mandelbrot/3 | 0.120 | 0.263 | 2.19× | 0.333 | 2.77× | ok |
| bg/mandelbrot/5 | 0.063 | 0.168 | 2.67× | 0.179 | 2.84× | ok |
| bg/mandelbrot/7 | 0.075 | 0.222 | 2.96× | 0.200 | 2.67× | ok |
| bg/mandelbrot/9 | 0.060 | 0.215 | 3.58× | 0.202 | 3.37× | ok |
| bg/nbody/1 | 0.050 | 0.179 | 3.58× | 0.189 | 3.78× | ok |
| bg/nbody/2 | 0.040 | 0.140 | 3.50× | 0.137 | 3.43× | ok |
| bg/nbody/3 | 0.041 | 0.140 | 3.41× | 0.131 | 3.20× | ok |
| bg/nbody/6 | 0.046 | 0.184 | 4.00× | 0.198 | 4.30× | ok |
| bg/pidigits/4 | 0.155 | 0.387 | 2.50× | 0.492 | 3.17× | ok |
| bg/pidigits/5 | 0.098 | 0.230 | 2.35× | 0.305 | 3.11× | ok |
| bg/revcomp/1 | 0.118 | 0.312 | 2.64× | 0.332 | 2.81× | ok |
| bg/revcomp/5 | 0.109 | 0.273 | 2.50× | 0.305 | 2.80× | ok |
| bg/spectralnorm/1 | 0.141 | 0.453 | 3.21× | 0.425 | 3.01× | ok |
| box2d | 2.326 | 8.584 | 3.69× | 8.295 | 3.57× | ok |
| fmt | 1.056 | 5.445 | 5.16× | 4.772 | 4.52× | ok |
| hexxagon | 0.381 | 1.232 | 3.23× | 1.367 | 3.59× | ok |
| lambda | 0.140 | 1.307 | 9.34× | 0.615 | 4.39× | ok |
| minisat | 0.172 | 1.171 | 6.81× | 0.772 | 4.49× | ok |
| nlohmann-json | 0.941 | 4.133 | 4.39× | 3.434 | 3.65× | ok |
| pugixml | 0.832 | 5.243 | 6.30× | 3.943 | 4.74× | ok |
| pugixml-tests | 6.572 | 39.657 | 6.03× | 28.900 | 4.40× | ok |
| rapidjson | 0.251 | 1.379 | 5.49× | 0.837 | 3.33× | ok |
| re2 | 4.083 | 21.103 | 5.17× | 11.637 | 2.85× | ok |
| re2-test-re2 | 7.333 | 31.565 | 4.30× | 26.783 | 3.65× | ok |
| re2-test-search | 7.603 | 28.090 | 3.69× | 21.607 | 2.84× | ok |
| tramp3d-v4 | 2.525 | 18.853 | 7.47× | 15.307 | 6.06× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.079 | 0.168 | 2.13× | 0.257 | 3.25× | ok |
| Adobe-C++/loop_unroll | 0.042 | 0.119 | 2.83× | 0.140 | 3.33× | ok |
| Adobe-C++/simple_types_constant_folding | 0.048 | 0.132 | 2.75× | 0.145 | 3.02× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.112 | 2.49× | 0.126 | 2.80× | ok |
| Adobe-C++/stepanov_abstraction | 0.044 | 0.084 | 1.91× | 0.146 | 3.32× | ok |
| Adobe-C++/stepanov_vector | 0.086 | 0.162 | 1.88× | 0.249 | 2.90× | ok |
| Bullet | 6.193 | 13.414 | 2.17× | 15.755 | 2.54× | ok |
| CLAMR | 2.521 | 6.193 | 2.46× | 7.496 | 2.97× | ok |
| CoyoteBench/almabench | 0.035 | 0.080 | 2.29× | 0.088 | 2.51× | ok |
| CoyoteBench/fftbench | 0.126 | 0.258 | 2.05× | 0.420 | 3.33× | ok |
| CoyoteBench/huffbench | 0.034 | 0.070 | 2.06× | 0.110 | 3.24× | ok |
| CoyoteBench/lpbench | 0.035 | 0.073 | 2.09× | 0.087 | 2.49× | ok |
| DOE/HACCKernels | 0.128 | 0.278 | 2.17× | 0.368 | 2.88× | ok |
| DOE/HPCCG | 0.775 | 1.643 | 2.12× | 2.242 | 2.89× | ok |
| DOE/PENNANT | 1.749 | 3.392 | 1.94× | 4.997 | 2.86× | ok |
| DOE/miniFE | 0.707 | 1.497 | 2.12× | 2.509 | 3.55× | ok |
| Misc-C++-EH/spirit | 0.424 | 1.032 | 2.43× | 1.358 | 3.20× | ok |
| Misc-C++-Large/ray | 0.119 | 0.268 | 2.25× | 0.318 | 2.67× | ok |
| Misc-C++-Large/sphereflake | 0.107 | 0.231 | 2.16× | 0.354 | 3.31× | ok |
| Misc-C++/bigfib | 0.131 | 0.277 | 2.11× | 0.375 | 2.86× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.074 | 1.95× | 0.103 | 2.71× | ok |
| Misc-C++/stepanov_container | 0.185 | 0.386 | 2.09× | 0.596 | 3.22× | ok |
| Misc-C++/stepanov_v1p2 | 0.039 | 0.076 | 1.95× | 0.101 | 2.59× | ok |
| PAQ8p | 0.061 | 0.145 | 2.38× | 0.176 | 2.89× | ok |
| Prolangs-C++/life | 0.004 | 0.012 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.030 | 2.31× | 0.042 | 3.23× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.092 | 0.196 | 2.13× | 0.316 | 3.43× | ok |
| Shootout-C++/ackermann | 0.103 | 0.209 | 2.03× | 0.254 | 2.47× | ok |
| Shootout-C++/ary3 | 0.097 | 0.212 | 2.19× | 0.276 | 2.85× | ok |
| Shootout-C++/fibo | 0.116 | 0.223 | 1.92× | 0.258 | 2.22× | ok |
| Shootout-C++/hash | 0.124 | 0.303 | 2.44× | 0.338 | 2.73× | ok |
| Shootout-C++/hash2 | 0.135 | 0.284 | 2.10× | 0.317 | 2.35× | ok |
| Shootout-C++/heapsort | 0.109 | 0.206 | 1.89× | 0.290 | 2.66× | ok |
| Shootout-C++/lists | 0.094 | 0.184 | 1.96× | 0.268 | 2.85× | ok |
| Shootout-C++/lists1 | 0.128 | 0.212 | 1.66× | 0.279 | 2.18× | ok |
| Shootout-C++/matrix | 0.082 | 0.186 | 2.27× | 0.250 | 3.05× | ok |
| Shootout-C++/methcall | 0.085 | 0.198 | 2.33× | 0.244 | 2.87× | ok |
| Shootout-C++/moments | 0.123 | 0.255 | 2.07× | 0.310 | 2.52× | ok |
| Shootout-C++/random | 0.104 | 0.213 | 2.05× | 0.277 | 2.66× | ok |
| Shootout-C++/sieve | 0.102 | 0.229 | 2.25× | 0.308 | 3.02× | ok |
| SmallPT | 0.036 | 0.069 | 1.92× | 0.095 | 2.64× | ok |
| Stanford/Bubblesort | 0.012 | 0.030 | 2.50× | 0.037 | 3.08× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.036 | 3.27× | ok |
| Stanford/Puzzle | 0.012 | 0.029 | 2.42× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.012 | 0.031 | 2.58× | 0.037 | 3.08× | ok |
| bg/binarytrees/2 | 0.089 | 0.188 | 2.11× | 0.253 | 2.84× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.084 | 1.87× | 0.107 | 2.38× | ok |
| bg/fasta/1 | 0.064 | 0.126 | 1.97× | 0.152 | 2.38× | ok |
| bg/fasta/2 | 0.065 | 0.114 | 1.75× | 0.154 | 2.37× | ok |
| bg/fasta/3 | 0.099 | 0.202 | 2.04× | 0.266 | 2.69× | ok |
| bg/fasta/4 | 0.100 | 0.169 | 1.69× | 0.297 | 2.97× | ok |
| bg/fasta/6 | 0.158 | 0.327 | 2.07× | 0.575 | 3.64× | ok |
| bg/mandelbrot/0 | 0.169 | 0.373 | 2.21× | 0.494 | 2.92× | ok |
| bg/mandelbrot/2 | 0.112 | 0.239 | 2.13× | 0.311 | 2.78× | ok |
| bg/mandelbrot/3 | 0.113 | 0.232 | 2.05× | 0.314 | 2.78× | ok |
| bg/mandelbrot/5 | 0.065 | 0.109 | 1.68× | 0.137 | 2.11× | ok |
| bg/mandelbrot/7 | 0.055 | 0.111 | 2.02× | 0.139 | 2.53× | ok |
| bg/mandelbrot/9 | 0.048 | 0.108 | 2.25× | 0.126 | 2.62× | ok |
| bg/nbody/1 | 0.034 | 0.071 | 2.09× | 0.094 | 2.76× | ok |
| bg/nbody/2 | 0.032 | 0.066 | 2.06× | 0.084 | 2.62× | ok |
| bg/nbody/3 | 0.032 | 0.070 | 2.19× | 0.092 | 2.88× | ok |
| bg/nbody/6 | 0.031 | 0.070 | 2.26× | 0.101 | 3.26× | ok |
| bg/pidigits/4 | 0.152 | 0.325 | 2.14× | 0.411 | 2.70× | ok |
| bg/pidigits/5 | 0.089 | 0.194 | 2.18× | 0.254 | 2.85× | ok |
| bg/revcomp/1 | 0.098 | 0.205 | 2.09× | 0.349 | 3.56× | ok |
| bg/revcomp/5 | 0.099 | 0.189 | 1.91× | 0.292 | 2.95× | ok |
| bg/spectralnorm/1 | 0.140 | 0.272 | 1.94× | 0.351 | 2.51× | ok |
| box2d | 1.729 | 3.838 | 2.22× | 6.066 | 3.51× | ok |
| fmt | 0.566 | 1.149 | 2.03× | 1.875 | 3.31× | ok |
| hexxagon | 0.339 | 0.647 | 1.91× | 1.001 | 2.95× | ok |
| lambda | 0.062 | 0.151 | 2.44× | 0.212 | 3.42× | ok |
| minisat | 0.069 | 0.186 | 2.70× | 0.245 | 3.55× | ok |
| nlohmann-json | 0.435 | 0.975 | 2.24× | 1.686 | 3.88× | ok |
| pugixml | 0.269 | 0.524 | 1.95× | 0.814 | 3.03× | ok |
| pugixml-tests | 3.904 | 9.079 | 2.33× | 12.753 | 3.27× | ok |
| rapidjson | 0.122 | 0.294 | 2.41× | 0.385 | 3.16× | ok |
| re2 | 3.796 | 8.212 | 2.16× | 7.189 | 1.89× | ok |
| re2-test-re2 | 5.369 | 11.572 | 2.16× | 16.534 | 3.08× | ok |
| re2-test-search | 5.423 | 11.686 | 2.15× | 17.336 | 3.20× | ok |
| tramp3d-v4 | 0.536 | 2.597 | 4.85× | 1.862 | 3.47× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
