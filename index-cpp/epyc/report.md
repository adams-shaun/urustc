# index-cpp benchmarks

Compiler checkout: `766be12ee87d207f9e4ec55feb3e06a1678d2e06` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.067× | 1.055× |
| Compile CPU | 6.443× | 5.291× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,096 |
| gcc | 540,112 | 280,921 | 486,102 |
| clang | 513,720 | 264,561 | 319,064 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.155 | 0.944 | 0.988 | 0.817× | 0.855× | — |
| Base64::Encode | 1.373 | 1.188 | 0.994 | 0.865× | 0.725× | — |
| Binarytrees::Arena | 2.115 | 2.165 | 2.140 | 1.024× | 1.013× | — |
| Binarytrees::Obj | 2.002 | 1.905 | 2.007 | 0.958× | 0.998× | — |
| Brainfuck::Array | 1.601 | 2.045 | 1.609 | 1.268× | 0.983× | gcc, clang |
| Brainfuck::Recursion | 1.252 | 1.177 | 1.148 | 0.939× | 0.918× | — |
| CLBG::Fannkuchredux | 0.913 | 0.977 | 0.909 | 1.071× | 0.977× | gcc |
| CLBG::Mandelbrot | 1.239 | 1.171 | 1.115 | 0.942× | 0.900× | — |
| CLBG::Nbody | 0.890 | 0.891 | 0.895 | 1.001× | 1.006× | — |
| CLBG::Spectralnorm | 0.892 | 0.926 | 1.576 | 1.038× | 1.766× | — |
| CSV::Parse | 0.877 | 0.823 | 0.903 | 0.938× | 1.037× | — |
| Calculator::Ast | 0.800 | 0.744 | 0.784 | 0.930× | 0.982× | — |
| Calculator::Interpreter | 1.080 | 1.012 | 1.123 | 0.932× | 1.036× | — |
| Compress::ArithDecode | 0.850 | 0.812 | 1.396 | 0.957× | 1.638× | — |
| Compress::ArithEncode | 0.875 | 0.854 | 0.951 | 0.976× | 1.088× | — |
| Compress::BWTDecode | 0.542 | 0.538 | 0.558 | 0.992× | 1.030× | — |
| Compress::BWTEncode | 0.897 | 0.855 | 0.996 | 0.959× | 1.105× | — |
| Compress::HuffDecode | 0.470 | 0.599 | 0.413 | 1.276× | 0.879× | — |
| Compress::HuffEncode | 0.722 | 0.776 | 0.919 | 1.078× | 1.273× | — |
| Compress::LZWDecode | 0.595 | 0.637 | 0.559 | 1.072× | 0.935× | — |
| Compress::LZWEncode | 0.998 | 0.978 | 0.995 | 0.978× | 0.998× | — |
| Distance::Jaro | 1.064 | 1.051 | 0.978 | 0.988× | 0.920× | — |
| Distance::NGram | 1.095 | 1.073 | 1.054 | 0.971× | 0.961× | — |
| Etc::CacheSimulation | 0.892 | 0.876 | 0.888 | 0.980× | 1.000× | — |
| Etc::GameOfLife | 1.006 | 0.954 | 0.993 | 0.931× | 0.990× | — |
| Etc::LogParser | 0.543 | 1.729 | 0.516 | 3.243× | 0.989× | gcc |
| Etc::NeuralNet | 0.962 | 0.832 | 0.821 | 0.907× | 0.851× | — |
| Etc::Sieve | 1.183 | 1.563 | 1.190 | 1.320× | 1.007× | — |
| Etc::TextRaytracer | 0.833 | 0.882 | 1.060 | 1.058× | 1.273× | — |
| Etc::Words | 1.003 | 0.964 | 1.004 | 0.958× | 1.001× | — |
| Graph::AStar | 0.968 | 1.179 | 0.954 | 1.214× | 0.989× | clang |
| Graph::BFS | 1.510 | 1.195 | 1.095 | 0.792× | 0.725× | — |
| Graph::DFS | 1.289 | 1.206 | 1.243 | 0.935× | 0.959× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.383 | 1.172 | 1.177 | 3.056× | 3.070× | — |
| Json::Generate | 0.773 | 0.776 | 0.788 | 1.000× | 1.021× | — |
| Json::ParseDom | 0.932 | 0.915 | 0.891 | 0.981× | 0.956× | — |
| Json::ParseMapping | 0.887 | 0.874 | 0.850 | 0.986× | 0.958× | — |
| Matmul::Single | 1.185 | 1.184 | 1.185 | 0.999× | 1.001× | — |
| Matmul::T16 | 2.308 | 2.296 | 2.308 | 0.995× | 0.998× | — |
| Matmul::T4 | 1.164 | 1.169 | 1.164 | 1.004× | 1.002× | — |
| Matmul::T8 | 1.204 | 1.203 | 1.198 | 1.000× | 0.997× | — |
| Maze::AStar | 1.081 | 0.982 | 1.103 | 0.910× | 1.013× | — |
| Maze::BFS | 0.882 | 0.871 | 0.895 | 0.991× | 1.012× | — |
| Maze::Generator | 1.224 | 1.251 | 1.252 | 1.012× | 1.022× | clang |
| Sort::Merge | 0.740 | 0.988 | 0.879 | 1.334× | 1.187× | — |
| Sort::Quick | 1.124 | 1.084 | 1.100 | 0.964× | 0.978× | — |
| Sort::Self | 1.057 | 1.041 | 1.058 | 0.984× | 1.001× | — |
| Template::Parse | 1.018 | 0.966 | 0.972 | 0.943× | 0.962× | — |
| Template::Regex | 1.045 | 1.063 | 1.142 | 1.019× | 1.093× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.996×.
Compile clang A/A CPU ratio: 0.997×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.4 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52760970501)
