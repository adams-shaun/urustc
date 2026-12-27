# index-cpp benchmarks

Compiler checkout: `0c4a0141ff667d5894e148d70b431c5af28f1f48` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.068× | 1.054× |
| Compile CPU | 6.549× | 5.435× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,178 |
| gcc | 540,112 | 280,921 | 486,082 |
| clang | 513,720 | 264,561 | 319,414 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.203 | 0.950 | 0.992 | 0.790× | 0.823× | — |
| Base64::Encode | 1.381 | 1.192 | 1.000 | 0.861× | 0.726× | — |
| Binarytrees::Arena | 2.102 | 2.163 | 2.131 | 1.031× | 1.016× | — |
| Binarytrees::Obj | 2.032 | 1.956 | 2.011 | 0.966× | 0.988× | gcc |
| Brainfuck::Array | 1.605 | 2.132 | 1.492 | 1.325× | 0.973× | gcc |
| Brainfuck::Recursion | 1.176 | 1.178 | 1.151 | 1.007× | 0.976× | clang |
| CLBG::Fannkuchredux | 0.917 | 0.976 | 0.909 | 1.059× | 0.986× | — |
| CLBG::Mandelbrot | 1.232 | 1.171 | 1.115 | 0.950× | 0.905× | — |
| CLBG::Nbody | 0.889 | 0.891 | 0.895 | 1.002× | 1.007× | — |
| CLBG::Spectralnorm | 0.893 | 0.926 | 1.575 | 1.038× | 1.766× | — |
| CSV::Parse | 0.868 | 0.823 | 0.902 | 0.949× | 1.036× | — |
| Calculator::Ast | 0.796 | 0.747 | 0.784 | 0.941× | 0.985× | gcc |
| Calculator::Interpreter | 1.156 | 1.091 | 1.201 | 0.958× | 1.033× | — |
| Compress::ArithDecode | 0.845 | 0.814 | 1.395 | 0.967× | 1.652× | — |
| Compress::ArithEncode | 0.870 | 0.853 | 0.952 | 0.980× | 1.094× | — |
| Compress::BWTDecode | 0.542 | 0.537 | 0.558 | 0.993× | 1.029× | — |
| Compress::BWTEncode | 0.869 | 0.853 | 0.980 | 0.975× | 1.142× | — |
| Compress::HuffDecode | 0.470 | 0.597 | 0.412 | 1.266× | 0.880× | — |
| Compress::HuffEncode | 0.790 | 0.774 | 0.917 | 0.980× | 1.159× | clang |
| Compress::LZWDecode | 0.594 | 0.612 | 0.560 | 1.028× | 0.944× | — |
| Compress::LZWEncode | 0.994 | 0.978 | 0.995 | 0.984× | 1.004× | — |
| Distance::Jaro | 1.058 | 1.051 | 0.977 | 0.993× | 0.923× | — |
| Distance::NGram | 1.095 | 1.071 | 1.049 | 0.977× | 0.960× | — |
| Etc::CacheSimulation | 0.894 | 0.877 | 0.889 | 0.982× | 0.994× | — |
| Etc::GameOfLife | 1.081 | 0.984 | 1.083 | 0.951× | 1.005× | gcc, clang |
| Etc::LogParser | 0.542 | 1.744 | 0.516 | 3.144× | 0.964× | clang |
| Etc::NeuralNet | 0.961 | 0.837 | 0.820 | 0.920× | 0.804× | gcc, clang |
| Etc::Sieve | 1.183 | 1.563 | 1.191 | 1.322× | 1.008× | — |
| Etc::TextRaytracer | 0.831 | 0.881 | 1.060 | 1.061× | 1.277× | — |
| Etc::Words | 1.000 | 0.968 | 1.010 | 0.962× | 1.005× | — |
| Graph::AStar | 1.022 | 1.236 | 1.000 | 1.209× | 0.978× | — |
| Graph::BFS | 1.659 | 1.300 | 1.171 | 0.787× | 0.709× | — |
| Graph::DFS | 1.293 | 1.206 | 1.235 | 0.933× | 0.957× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.119× | — |
| Hash::SHA256 | 0.383 | 1.171 | 1.177 | 3.054× | 3.068× | — |
| Json::Generate | 0.783 | 0.777 | 0.789 | 0.992× | 1.010× | — |
| Json::ParseDom | 0.947 | 0.919 | 0.903 | 0.966× | 0.956× | — |
| Json::ParseMapping | 0.904 | 0.879 | 0.857 | 0.974× | 0.951× | — |
| Matmul::Single | 1.184 | 1.183 | 1.184 | 1.000× | 1.000× | — |
| Matmul::T16 | 2.309 | 2.300 | 2.295 | 0.992× | 0.989× | — |
| Matmul::T4 | 1.163 | 1.167 | 1.162 | 1.004× | 0.999× | — |
| Matmul::T8 | 1.200 | 1.200 | 1.196 | 1.002× | 0.995× | — |
| Maze::AStar | 1.210 | 1.158 | 1.327 | 0.932× | 1.125× | clang |
| Maze::BFS | 1.077 | 1.089 | 1.099 | 1.008× | 1.049× | clang |
| Maze::Generator | 1.242 | 1.284 | 1.266 | 1.027× | 1.034× | clang |
| Sort::Merge | 0.740 | 0.986 | 0.878 | 1.333× | 1.187× | — |
| Sort::Quick | 1.127 | 1.085 | 1.099 | 0.963× | 0.976× | — |
| Sort::Self | 1.081 | 1.040 | 1.057 | 0.963× | 0.978× | — |
| Template::Parse | 1.070 | 1.051 | 1.006 | 0.917× | 0.927× | gcc |
| Template::Regex | 1.058 | 1.109 | 1.177 | 1.061× | 1.111× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.998×.
Compile clang A/A CPU ratio: 1.001×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52022797653)
