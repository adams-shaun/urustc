# Public benchmarks: Intel (GitHub)

Measured compiler: [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) · [CI run](https://github.com/urustc/urustc/actions/runs/52069929121) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.31× | 79 | 2.99× | 79 |
| Compile CPU, `-O0` | 3.08× | 79 | 3.19× | 79 |
| Compile CPU, `-O3` | 4.36× | 81 | 3.87× | 81 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.65× | 81 | 2.21× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.26× | 81 | 1.18× | 81 |
| Run CPU, `-O3` | 1.05× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.979 to 1.025; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.101 | 0.368 | 3.64× | 0.272 | 2.69× | ok |
| Adobe-C++/loop_unroll | 0.079 | 0.772 | 9.77× | 0.291 | 3.68× | ok |
| Adobe-C++/simple_types_constant_folding | 0.085 | 0.894 | 10.52× | 0.350 | 4.12× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.075 | 0.663 | 8.84× | 0.297 | 3.96× | ok |
| Adobe-C++/stepanov_abstraction | 0.057 | 0.243 | 4.26× | 0.207 | 3.63× | ok |
| Adobe-C++/stepanov_vector | 0.112 | 0.406 | 3.62× | 0.309 | 2.76× | ok |
| Bullet | 6.973 | 25.254 | 3.62× | 25.024 | 3.59× | ok |
| CLAMR | 3.906 | 12.751 | 3.26× | 11.215 | 2.87× | ok |
| CoyoteBench/almabench | 0.042 | 0.113 | 2.69× | 0.116 | 2.76× | ok |
| CoyoteBench/fftbench | 0.155 | 0.372 | 2.40× | 0.526 | 3.39× | ok |
| CoyoteBench/huffbench | 0.041 | 0.098 | 2.39× | 0.138 | 3.37× | ok |
| CoyoteBench/lpbench | 0.041 | 0.100 | 2.44× | 0.143 | 3.49× | ok |
| DOE/HACCKernels | 0.162 | 0.434 | 2.68× | 0.496 | 3.06× | ok |
| DOE/HPCCG | 0.939 | 2.339 | 2.49× | 3.580 | 3.81× | ok |
| DOE/PENNANT | 2.205 | 5.623 | 2.55× | 6.067 | 2.75× | ok |
| DOE/miniFE | 0.875 | 3.227 | 3.69× | 3.429 | 3.92× | ok |
| Misc-C++-EH/spirit | 0.669 | 3.660 | 5.47× | 3.072 | 4.59× | ok |
| Misc-C++-Large/ray | 0.165 | 0.409 | 2.48× | 0.431 | 2.61× | ok |
| Misc-C++-Large/sphereflake | 0.129 | 0.351 | 2.72× | 0.379 | 2.94× | ok |
| Misc-C++/bigfib | 0.158 | 0.547 | 3.46× | 0.497 | 3.15× | ok |
| Misc-C++/oopack_v1p8 | 0.045 | 0.129 | 2.87× | 0.130 | 2.89× | ok |
| Misc-C++/stepanov_container | 0.218 | 0.821 | 3.77× | 0.697 | 3.20× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.165 | 3.59× | 0.142 | 3.09× | ok |
| PAQ8p | 0.092 | 0.608 | 6.61× | 0.360 | 3.91× | ok |
| Prolangs-C++/life | 0.005 | 0.042 | — | 0.037 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.091 | 6.07× | 0.064 | 4.27× | ok |
| Prolangs-C++/primes | 0.007 | 0.032 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.104 | 0.242 | 2.33× | 0.311 | 2.99× | ok |
| Shootout-C++/ackermann | 0.100 | 0.237 | 2.37× | 0.307 | 3.07× | ok |
| Shootout-C++/ary3 | 0.121 | 0.289 | 2.39× | 0.388 | 3.21× | ok |
| Shootout-C++/fibo | 0.100 | 0.221 | 2.21× | 0.298 | 2.98× | ok |
| Shootout-C++/hash | 0.144 | 0.363 | 2.52× | 0.444 | 3.08× | ok |
| Shootout-C++/hash2 | 0.159 | 0.403 | 2.53× | 0.450 | 2.83× | ok |
| Shootout-C++/heapsort | 0.128 | 0.261 | 2.04× | 0.376 | 2.94× | ok |
| Shootout-C++/lists | 0.114 | 0.289 | 2.54× | 0.348 | 3.05× | ok |
| Shootout-C++/lists1 | 0.123 | 0.332 | 2.70× | 0.378 | 3.07× | ok |
| Shootout-C++/matrix | 0.100 | 0.218 | 2.18× | 0.302 | 3.02× | ok |
| Shootout-C++/methcall | 0.103 | 0.234 | 2.27× | 0.317 | 3.08× | ok |
| Shootout-C++/moments | 0.142 | 0.361 | 2.54× | 0.401 | 2.82× | ok |
| Shootout-C++/random | 0.122 | 0.257 | 2.11× | 0.361 | 2.96× | ok |
| Shootout-C++/sieve | 0.122 | 0.333 | 2.73× | 0.449 | 3.68× | ok |
| SmallPT | 0.040 | 0.110 | 2.75× | 0.118 | 2.95× | ok |
| Stanford/Bubblesort | 0.013 | 0.039 | 3.00× | 0.043 | 3.31× | ok |
| Stanford/FloatMM | 0.012 | 0.039 | 3.25× | 0.042 | 3.50× | ok |
| Stanford/Puzzle | 0.014 | 0.052 | 3.71× | 0.048 | 3.43× | ok |
| Stanford/Treesort | 0.013 | 0.041 | 3.15× | 0.045 | 3.46× | ok |
| bg/binarytrees/2 | 0.117 | 0.238 | 2.03× | 0.332 | 2.84× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.100 | 1.89× | 0.135 | 2.55× | ok |
| bg/fasta/1 | 0.083 | 0.185 | 2.23× | 0.221 | 2.66× | ok |
| bg/fasta/2 | 0.085 | 0.173 | 2.04× | 0.200 | 2.35× | ok |
| bg/fasta/3 | 0.118 | 0.289 | 2.45× | 0.392 | 3.32× | ok |
| bg/fasta/4 | 0.111 | 0.241 | 2.17× | 0.358 | 3.23× | ok |
| bg/fasta/6 | 0.203 | 0.656 | 3.23× | 0.701 | 3.45× | ok |
| bg/mandelbrot/0 | 0.210 | 0.623 | 2.97× | 0.650 | 3.10× | ok |
| bg/mandelbrot/2 | 0.125 | 0.312 | 2.50× | 0.371 | 2.97× | ok |
| bg/mandelbrot/3 | 0.157 | 0.314 | 2.00× | 0.390 | 2.48× | ok |
| bg/mandelbrot/5 | 0.070 | 0.156 | 2.23× | 0.197 | 2.81× | ok |
| bg/mandelbrot/7 | 0.072 | 0.192 | 2.67× | 0.217 | 3.01× | ok |
| bg/mandelbrot/9 | 0.061 | 0.158 | 2.59× | 0.202 | 3.31× | ok |
| bg/nbody/1 | 0.039 | 0.154 | 3.95× | 0.134 | 3.44× | ok |
| bg/nbody/2 | 0.043 | 0.106 | 2.47× | 0.109 | 2.53× | ok |
| bg/nbody/3 | 0.044 | 0.108 | 2.45× | 0.114 | 2.59× | ok |
| bg/nbody/6 | 0.044 | 0.134 | 3.05× | 0.126 | 2.86× | ok |
| bg/pidigits/4 | 0.169 | 0.422 | 2.50× | 0.593 | 3.51× | ok |
| bg/pidigits/5 | 0.120 | 0.267 | 2.23× | 0.320 | 2.67× | ok |
| bg/revcomp/1 | 0.122 | 0.290 | 2.38× | 0.388 | 3.18× | ok |
| bg/revcomp/5 | 0.119 | 0.294 | 2.47× | 0.406 | 3.41× | ok |
| bg/spectralnorm/1 | 0.177 | 0.373 | 2.11× | 0.566 | 3.20× | ok |
| box2d | 2.236 | 6.320 | 2.83× | 5.527 | 2.47× | ok |
| fmt | 0.720 | 3.407 | 4.73× | 3.149 | 4.37× | ok |
| hexxagon | 0.383 | 0.983 | 2.57× | 1.112 | 2.90× | ok |
| lambda | 0.080 | 0.442 | 5.53× | 0.326 | 4.08× | ok |
| minisat | 0.094 | 0.394 | 4.19× | 0.326 | 3.47× | ok |
| nlohmann-json | 0.617 | 2.658 | 4.31× | 2.660 | 4.31× | ok |
| pugixml | 0.371 | 1.614 | 4.35× | 1.564 | 4.22× | ok |
| pugixml-tests | 5.563 | 21.492 | 3.86× | 19.393 | 3.49× | ok |
| rapidjson | 0.178 | 0.663 | 3.72× | 0.576 | 3.24× | ok |
| re2 | 4.782 | 15.159 | 3.17× | 9.882 | 2.07× | ok |
| re2-test-re2 | 7.044 | 21.088 | 2.99× | 23.550 | 3.34× | ok |
| re2-test-search | 6.921 | 20.137 | 2.91× | 23.587 | 3.41× | ok |
| tramp3d-v4 | 0.973 | 11.673 | 12.00× | 3.835 | 3.94× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.166 | 1.346 | 8.11× | 0.813 | 4.90× | ok |
| Adobe-C++/loop_unroll | 0.714 | 7.755 | 10.86× | 6.778 | 9.49× | ok |
| Adobe-C++/simple_types_constant_folding | 0.362 | 3.982 | 11.00× | 2.976 | 8.22× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.325 | 3.399 | 10.46× | 2.407 | 7.41× | ok |
| Adobe-C++/stepanov_abstraction | 0.163 | 1.394 | 8.55× | 0.653 | 4.01× | ok |
| Adobe-C++/stepanov_vector | 0.173 | 2.049 | 11.84× | 0.927 | 5.36× | ok |
| Bullet | 8.811 | 54.694 | 6.21× | 41.028 | 4.66× | ok |
| CLAMR | 6.418 | 33.880 | 5.28× | 25.111 | 3.91× | ok |
| CoyoteBench/almabench | 0.047 | 0.228 | 4.85× | 0.168 | 3.57× | ok |
| CoyoteBench/fftbench | 0.195 | 0.614 | 3.15× | 0.756 | 3.88× | ok |
| CoyoteBench/huffbench | 0.056 | 0.321 | 5.73× | 0.203 | 3.62× | ok |
| CoyoteBench/lpbench | 0.053 | 0.246 | 4.64× | 0.308 | 5.81× | ok |
| DOE/HACCKernels | 0.172 | 0.560 | 3.26× | 0.588 | 3.42× | ok |
| DOE/HPCCG | 1.040 | 3.325 | 3.20× | 4.081 | 3.92× | ok |
| DOE/PENNANT | 2.464 | 8.598 | 3.49× | 8.309 | 3.37× | ok |
| DOE/miniFE | 1.277 | 5.715 | 4.48× | 5.288 | 4.14× | ok |
| Misc-C++-EH/spirit | 0.975 | 5.018 | 5.15× | 4.890 | 5.02× | ok |
| Misc-C++-Large/ray | 0.153 | 0.686 | 4.48× | 0.504 | 3.29× | ok |
| Misc-C++-Large/sphereflake | 0.145 | 1.031 | 7.11× | 0.514 | 3.54× | ok |
| Misc-C++/bigfib | 0.192 | 0.788 | 4.10× | 0.703 | 3.66× | ok |
| Misc-C++/oopack_v1p8 | 0.055 | 0.250 | 4.55× | 0.225 | 4.09× | ok |
| Misc-C++/stepanov_container | 0.287 | 1.172 | 4.08× | 1.162 | 4.05× | ok |
| Misc-C++/stepanov_v1p2 | 0.054 | 0.282 | 5.22× | 0.257 | 4.76× | ok |
| PAQ8p | 0.413 | 5.191 | 12.57× | 2.442 | 5.91× | ok |
| Prolangs-C++/life | 0.013 | 0.138 | 10.62× | 0.088 | 6.77× | ok |
| Prolangs-C++/ocean | 0.031 | 0.288 | 9.29× | 0.155 | 5.00× | ok |
| Prolangs-C++/primes | 0.010 | 0.047 | 4.70× | 0.043 | 4.30× | ok |
| Shootout-C++-EH/except | 0.106 | 0.281 | 2.65× | 0.338 | 3.19× | ok |
| Shootout-C++/ackermann | 0.105 | 0.299 | 2.85× | 0.331 | 3.15× | ok |
| Shootout-C++/ary3 | 0.119 | 0.378 | 3.18× | 0.392 | 3.29× | ok |
| Shootout-C++/fibo | 0.104 | 0.315 | 3.03× | 0.289 | 2.78× | ok |
| Shootout-C++/hash | 0.169 | 0.483 | 2.86× | 0.573 | 3.39× | ok |
| Shootout-C++/hash2 | 0.168 | 0.631 | 3.76× | 0.632 | 3.76× | ok |
| Shootout-C++/heapsort | 0.139 | 0.328 | 2.36× | 0.399 | 2.87× | ok |
| Shootout-C++/lists | 0.120 | 0.327 | 2.73× | 0.410 | 3.42× | ok |
| Shootout-C++/lists1 | 0.134 | 0.395 | 2.95× | 0.432 | 3.22× | ok |
| Shootout-C++/matrix | 0.110 | 0.292 | 2.65× | 0.441 | 4.01× | ok |
| Shootout-C++/methcall | 0.109 | 0.276 | 2.53× | 0.314 | 2.88× | ok |
| Shootout-C++/moments | 0.153 | 0.445 | 2.91× | 0.481 | 3.14× | ok |
| Shootout-C++/random | 0.127 | 0.289 | 2.28× | 0.341 | 2.69× | ok |
| Shootout-C++/sieve | 0.134 | 0.357 | 2.66× | 0.417 | 3.11× | ok |
| SmallPT | 0.057 | 0.407 | 7.14× | 0.228 | 4.00× | ok |
| Stanford/Bubblesort | 0.016 | 0.076 | 4.75× | 0.065 | 4.06× | ok |
| Stanford/FloatMM | 0.017 | 0.087 | 5.12× | 0.091 | 5.35× | ok |
| Stanford/Puzzle | 0.030 | 0.181 | 6.03× | 0.167 | 5.57× | ok |
| Stanford/Treesort | 0.019 | 0.120 | 6.32× | 0.070 | 3.68× | ok |
| bg/binarytrees/2 | 0.107 | 0.617 | 5.77× | 0.346 | 3.23× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.181 | 3.12× | 0.175 | 3.02× | ok |
| bg/fasta/1 | 0.091 | 0.250 | 2.75× | 0.272 | 2.99× | ok |
| bg/fasta/2 | 0.086 | 0.223 | 2.59× | 0.246 | 2.86× | ok |
| bg/fasta/3 | 0.122 | 0.314 | 2.57× | 0.418 | 3.43× | ok |
| bg/fasta/4 | 0.132 | 0.273 | 2.07× | 0.332 | 2.52× | ok |
| bg/fasta/6 | 0.240 | 0.714 | 2.97× | 0.719 | 3.00× | ok |
| bg/mandelbrot/0 | 0.244 | 0.995 | 4.08× | 0.940 | 3.85× | ok |
| bg/mandelbrot/2 | 0.131 | 0.422 | 3.22× | 0.410 | 3.13× | ok |
| bg/mandelbrot/3 | 0.137 | 0.363 | 2.65× | 0.417 | 3.04× | ok |
| bg/mandelbrot/5 | 0.075 | 0.210 | 2.80× | 0.234 | 3.12× | ok |
| bg/mandelbrot/7 | 0.082 | 0.295 | 3.60× | 0.277 | 3.38× | ok |
| bg/mandelbrot/9 | 0.069 | 0.252 | 3.65× | 0.237 | 3.43× | ok |
| bg/nbody/1 | 0.058 | 0.243 | 4.19× | 0.269 | 4.64× | ok |
| bg/nbody/2 | 0.047 | 0.201 | 4.28× | 0.169 | 3.60× | ok |
| bg/nbody/3 | 0.049 | 0.171 | 3.49× | 0.172 | 3.51× | ok |
| bg/nbody/6 | 0.055 | 0.236 | 4.29× | 0.229 | 4.16× | ok |
| bg/pidigits/4 | 0.186 | 0.480 | 2.58× | 0.674 | 3.62× | ok |
| bg/pidigits/5 | 0.129 | 0.299 | 2.32× | 0.344 | 2.67× | ok |
| bg/revcomp/1 | 0.147 | 0.328 | 2.23× | 0.447 | 3.04× | ok |
| bg/revcomp/5 | 0.126 | 0.350 | 2.78× | 0.447 | 3.55× | ok |
| bg/spectralnorm/1 | 0.182 | 0.489 | 2.69× | 0.593 | 3.26× | ok |
| box2d | 2.637 | 11.110 | 4.21× | 10.224 | 3.88× | ok |
| fmt | 1.361 | 7.436 | 5.46× | 4.915 | 3.61× | ok |
| hexxagon | 0.446 | 1.569 | 3.52× | 1.449 | 3.25× | ok |
| lambda | 0.170 | 1.606 | 9.45× | 0.780 | 4.59× | ok |
| minisat | 0.194 | 1.478 | 7.62× | 0.894 | 4.61× | ok |
| nlohmann-json | 1.063 | 4.991 | 4.70× | 4.150 | 3.90× | ok |
| pugixml | 0.919 | 6.770 | 7.37× | 5.481 | 5.96× | ok |
| pugixml-tests | 7.744 | 50.343 | 6.50× | 34.843 | 4.50× | ok |
| rapidjson | 0.311 | 1.716 | 5.52× | 1.019 | 3.28× | ok |
| re2 | 3.744 | 26.833 | 7.17× | 14.046 | 3.75× | ok |
| re2-test-re2 | 8.324 | 37.711 | 4.53× | 33.726 | 4.05× | ok |
| re2-test-search | 7.961 | 34.106 | 4.28× | 27.826 | 3.50× | ok |
| tramp3d-v4 | 3.029 | 26.126 | 8.63× | 18.194 | 6.01× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.093 | 0.210 | 2.26× | 0.237 | 2.55× | ok |
| Adobe-C++/loop_unroll | 0.054 | 0.154 | 2.85× | 0.168 | 3.11× | ok |
| Adobe-C++/simple_types_constant_folding | 0.056 | 0.166 | 2.96× | 0.181 | 3.23× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.054 | 0.145 | 2.69× | 0.157 | 2.91× | ok |
| Adobe-C++/stepanov_abstraction | 0.046 | 0.099 | 2.15× | 0.156 | 3.39× | ok |
| Adobe-C++/stepanov_vector | 0.100 | 0.183 | 1.83× | 0.250 | 2.50× | ok |
| Bullet | 6.510 | 16.766 | 2.58× | 19.788 | 3.04× | ok |
| CLAMR | 3.412 | 7.345 | 2.15× | 9.122 | 2.67× | ok |
| CoyoteBench/almabench | 0.041 | 0.098 | 2.39× | 0.108 | 2.63× | ok |
| CoyoteBench/fftbench | 0.151 | 0.333 | 2.21× | 0.501 | 3.32× | ok |
| CoyoteBench/huffbench | 0.039 | 0.084 | 2.15× | 0.129 | 3.31× | ok |
| CoyoteBench/lpbench | 0.040 | 0.082 | 2.05× | 0.132 | 3.30× | ok |
| DOE/HACCKernels | 0.159 | 0.398 | 2.50× | 0.461 | 2.90× | ok |
| DOE/HPCCG | 0.908 | 2.035 | 2.24× | 3.390 | 3.73× | ok |
| DOE/PENNANT | 2.034 | 4.318 | 2.12× | 5.449 | 2.68× | ok |
| DOE/miniFE | 0.803 | 2.203 | 2.74× | 2.983 | 3.71× | ok |
| Misc-C++-EH/spirit | 0.424 | 1.318 | 3.11× | 1.922 | 4.53× | ok |
| Misc-C++-Large/ray | 0.159 | 0.347 | 2.18× | 0.397 | 2.50× | ok |
| Misc-C++-Large/sphereflake | 0.125 | 0.308 | 2.46× | 0.357 | 2.86× | ok |
| Misc-C++/bigfib | 0.159 | 0.381 | 2.40× | 0.511 | 3.21× | ok |
| Misc-C++/oopack_v1p8 | 0.049 | 0.094 | 1.92× | 0.118 | 2.41× | ok |
| Misc-C++/stepanov_container | 0.203 | 0.508 | 2.50× | 0.587 | 2.89× | ok |
| Misc-C++/stepanov_v1p2 | 0.043 | 0.091 | 2.12× | 0.118 | 2.74× | ok |
| PAQ8p | 0.063 | 0.163 | 2.59× | 0.213 | 3.38× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.033 | 2.75× | 0.043 | 3.58× | ok |
| Prolangs-C++/primes | 0.007 | 0.022 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.101 | 0.244 | 2.42× | 0.291 | 2.88× | ok |
| Shootout-C++/ackermann | 0.099 | 0.240 | 2.42× | 0.293 | 2.96× | ok |
| Shootout-C++/ary3 | 0.117 | 0.240 | 2.05× | 0.327 | 2.79× | ok |
| Shootout-C++/fibo | 0.098 | 0.230 | 2.35× | 0.288 | 2.94× | ok |
| Shootout-C++/hash | 0.137 | 0.276 | 2.01× | 0.395 | 2.88× | ok |
| Shootout-C++/hash2 | 0.148 | 0.303 | 2.05× | 0.399 | 2.70× | ok |
| Shootout-C++/heapsort | 0.129 | 0.260 | 2.02× | 0.348 | 2.70× | ok |
| Shootout-C++/lists | 0.108 | 0.246 | 2.28× | 0.317 | 2.94× | ok |
| Shootout-C++/lists1 | 0.117 | 0.278 | 2.38× | 0.344 | 2.94× | ok |
| Shootout-C++/matrix | 0.098 | 0.216 | 2.20× | 0.288 | 2.94× | ok |
| Shootout-C++/methcall | 0.102 | 0.231 | 2.26× | 0.305 | 2.99× | ok |
| Shootout-C++/moments | 0.135 | 0.288 | 2.13× | 0.364 | 2.70× | ok |
| Shootout-C++/random | 0.123 | 0.261 | 2.12× | 0.348 | 2.83× | ok |
| Shootout-C++/sieve | 0.116 | 0.274 | 2.36× | 0.414 | 3.57× | ok |
| SmallPT | 0.039 | 0.071 | 1.82× | 0.107 | 2.74× | ok |
| Stanford/Bubblesort | 0.013 | 0.034 | 2.62× | 0.041 | 3.15× | ok |
| Stanford/FloatMM | 0.012 | 0.033 | 2.75× | 0.040 | 3.33× | ok |
| Stanford/Puzzle | 0.014 | 0.037 | 2.64× | 0.043 | 3.07× | ok |
| Stanford/Treesort | 0.013 | 0.034 | 2.62× | 0.042 | 3.23× | ok |
| bg/binarytrees/2 | 0.106 | 0.237 | 2.24× | 0.317 | 2.99× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.087 | 1.67× | 0.129 | 2.48× | ok |
| bg/fasta/1 | 0.080 | 0.164 | 2.05× | 0.204 | 2.55× | ok |
| bg/fasta/2 | 0.084 | 0.141 | 1.68× | 0.181 | 2.15× | ok |
| bg/fasta/3 | 0.115 | 0.277 | 2.41× | 0.341 | 2.97× | ok |
| bg/fasta/4 | 0.109 | 0.237 | 2.17× | 0.334 | 3.06× | ok |
| bg/fasta/6 | 0.182 | 0.441 | 2.42× | 0.644 | 3.54× | ok |
| bg/mandelbrot/0 | 0.184 | 0.502 | 2.73× | 0.578 | 3.14× | ok |
| bg/mandelbrot/2 | 0.122 | 0.279 | 2.29× | 0.426 | 3.49× | ok |
| bg/mandelbrot/3 | 0.152 | 0.310 | 2.04× | 0.378 | 2.49× | ok |
| bg/mandelbrot/5 | 0.067 | 0.132 | 1.97× | 0.181 | 2.70× | ok |
| bg/mandelbrot/7 | 0.068 | 0.144 | 2.12× | 0.179 | 2.63× | ok |
| bg/mandelbrot/9 | 0.057 | 0.118 | 2.07× | 0.180 | 3.16× | ok |
| bg/nbody/1 | 0.039 | 0.093 | 2.38× | 0.112 | 2.87× | ok |
| bg/nbody/2 | 0.042 | 0.089 | 2.12× | 0.102 | 2.43× | ok |
| bg/nbody/3 | 0.043 | 0.091 | 2.12× | 0.108 | 2.51× | ok |
| bg/nbody/6 | 0.042 | 0.080 | 1.90× | 0.106 | 2.52× | ok |
| bg/pidigits/4 | 0.165 | 0.383 | 2.32× | 0.527 | 3.19× | ok |
| bg/pidigits/5 | 0.120 | 0.255 | 2.12× | 0.333 | 2.77× | ok |
| bg/revcomp/1 | 0.116 | 0.235 | 2.03× | 0.341 | 2.94× | ok |
| bg/revcomp/5 | 0.116 | 0.246 | 2.12× | 0.367 | 3.16× | ok |
| bg/spectralnorm/1 | 0.153 | 0.347 | 2.27× | 0.543 | 3.55× | ok |
| box2d | 2.040 | 4.457 | 2.18× | 4.087 | 2.00× | ok |
| fmt | 0.645 | 1.584 | 2.46× | 2.526 | 3.92× | ok |
| hexxagon | 0.374 | 0.912 | 2.44× | 1.046 | 2.80× | ok |
| lambda | 0.062 | 0.193 | 3.11× | 0.236 | 3.81× | ok |
| minisat | 0.077 | 0.182 | 2.36× | 0.233 | 3.03× | ok |
| nlohmann-json | 0.500 | 1.165 | 2.33× | 2.060 | 4.12× | ok |
| pugixml | 0.303 | 0.643 | 2.12× | 1.111 | 3.67× | ok |
| pugixml-tests | 4.671 | 11.134 | 2.38× | 15.379 | 3.29× | ok |
| rapidjson | 0.141 | 0.365 | 2.59× | 0.441 | 3.13× | ok |
| re2 | 4.314 | 10.063 | 2.33× | 8.428 | 1.95× | ok |
| re2-test-re2 | 6.346 | 14.395 | 2.27× | 19.808 | 3.12× | ok |
| re2-test-search | 6.327 | 14.352 | 2.27× | 20.779 | 3.28× | ok |
| tramp3d-v4 | 0.572 | 3.360 | 5.87× | 2.241 | 3.92× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
