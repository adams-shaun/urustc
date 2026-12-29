# index-cpp benchmarks

Compiler checkout: `7acb7850c23494116f6b41d0134ea4567229e447` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.066× | 1.061× |
| Compile CPU | 6.542× | 5.508× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 304,530 | 234,190 |
| gcc | 540,112 | 280,921 | 486,038 |
| clang | 513,720 | 264,561 | 319,254 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.211 | 0.958 | 0.999 | 0.785× | 0.826× | clang |
| Base64::Encode | 1.389 | 1.212 | 1.014 | 0.865× | 0.737× | — |
| Binarytrees::Arena | 2.102 | 2.159 | 2.137 | 1.022× | 1.017× | gcc |
| Binarytrees::Obj | 2.007 | 2.002 | 2.006 | 0.965× | 1.005× | gcc, clang |
| Brainfuck::Array | 2.109 | 2.137 | 1.457 | 0.964× | 0.671× | clang |
| Brainfuck::Recursion | 1.012 | 1.179 | 1.147 | 1.160× | 1.135× | — |
| CLBG::Fannkuchredux | 0.930 | 0.973 | 0.905 | 1.054× | 0.977× | — |
| CLBG::Mandelbrot | 1.233 | 1.171 | 1.115 | 0.950× | 0.904× | — |
| CLBG::Nbody | 0.890 | 0.892 | 0.895 | 1.002× | 1.004× | — |
| CLBG::Spectralnorm | 0.893 | 0.928 | 1.577 | 1.040× | 1.767× | — |
| CSV::Parse | 0.873 | 0.827 | 0.903 | 0.946× | 1.028× | — |
| Calculator::Ast | 0.790 | 0.788 | 0.798 | 1.006× | 1.009× | clang |
| Calculator::Interpreter | 1.304 | 1.171 | 1.275 | 0.888× | 0.995× | gcc |
| Compress::ArithDecode | 0.846 | 0.812 | 1.395 | 0.962× | 1.647× | — |
| Compress::ArithEncode | 0.884 | 0.855 | 0.952 | 0.966× | 1.077× | — |
| Compress::BWTDecode | 0.544 | 0.541 | 0.562 | 0.994× | 1.034× | clang |
| Compress::BWTEncode | 0.905 | 0.855 | 0.987 | 0.947× | 1.089× | — |
| Compress::HuffDecode | 0.472 | 0.599 | 0.413 | 1.263× | 0.876× | — |
| Compress::HuffEncode | 0.726 | 0.782 | 0.918 | 1.076× | 1.260× | — |
| Compress::LZWDecode | 0.599 | 0.617 | 0.560 | 1.033× | 0.930× | clang |
| Compress::LZWEncode | 0.996 | 0.980 | 1.000 | 0.978× | 1.003× | clang |
| Distance::Jaro | 1.063 | 1.051 | 0.978 | 0.989× | 0.922× | — |
| Distance::NGram | 1.099 | 1.072 | 1.051 | 0.976× | 0.956× | clang |
| Etc::CacheSimulation | 0.883 | 0.877 | 0.896 | 0.992× | 1.014× | — |
| Etc::GameOfLife | 1.268 | 1.321 | 1.333 | 0.948× | 1.008× | gcc |
| Etc::LogParser | 0.534 | 1.739 | 0.520 | 3.248× | 0.989× | gcc |
| Etc::NeuralNet | 0.964 | 0.832 | 0.821 | 0.870× | 0.853× | gcc, clang |
| Etc::Sieve | 1.183 | 1.566 | 1.194 | 1.322× | 1.007× | — |
| Etc::TextRaytracer | 0.831 | 0.881 | 1.063 | 1.060× | 1.279× | — |
| Etc::Words | 1.006 | 0.964 | 1.012 | 0.952× | 1.001× | gcc |
| Graph::AStar | 1.045 | 1.242 | 1.022 | 1.178× | 0.983× | gcc |
| Graph::BFS | 1.716 | 1.385 | 1.248 | 0.789× | 0.742× | — |
| Graph::DFS | 1.317 | 1.232 | 1.263 | 0.925× | 0.963× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.383 | 1.171 | 1.177 | 3.069× | 3.091× | — |
| Json::Generate | 0.780 | 0.782 | 0.794 | 1.004× | 1.017× | — |
| Json::ParseDom | 0.962 | 0.919 | 0.911 | 0.952× | 0.950× | — |
| Json::ParseMapping | 0.915 | 0.881 | 0.863 | 0.962× | 0.940× | — |
| Matmul::Single | 1.186 | 1.184 | 1.188 | 0.999× | 1.000× | — |
| Matmul::T16 | 2.304 | 2.315 | 2.311 | 1.004× | 1.002× | — |
| Matmul::T4 | 1.165 | 1.171 | 1.165 | 1.006× | 0.998× | — |
| Matmul::T8 | 1.203 | 1.205 | 1.200 | 1.003× | 0.995× | — |
| Maze::AStar | 1.371 | 1.359 | 1.518 | 0.973× | 1.136× | gcc |
| Maze::BFS | 1.296 | 1.316 | 1.329 | 0.980× | 1.055× | — |
| Maze::Generator | 1.312 | 1.371 | 1.379 | 1.017× | 1.069× | — |
| Sort::Merge | 0.738 | 0.988 | 0.879 | 1.339× | 1.193× | — |
| Sort::Quick | 1.123 | 1.085 | 1.100 | 0.966× | 0.980× | — |
| Sort::Self | 1.064 | 1.042 | 1.058 | 0.980× | 0.994× | — |
| Template::Parse | 1.335 | 1.429 | 1.497 | 1.001× | 1.219× | gcc, clang |
| Template::Regex | 1.187 | 1.350 | 1.357 | 1.099× | 1.131× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.999×.
Compile clang A/A CPU ratio: 1.003×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52422796166)
