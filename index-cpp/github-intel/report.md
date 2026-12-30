# index-cpp benchmarks

Compiler checkout: `766be12ee87d207f9e4ec55feb3e06a1678d2e06` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.095× | 1.073× |
| Compile CPU | 6.313× | 5.109× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,054 |
| gcc | 540,112 | 280,921 | 486,050 |
| clang | 513,720 | 264,561 | 319,382 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.948 | 0.821 | 0.913 | 0.864× | 0.965× | — |
| Base64::Encode | 1.076 | 1.079 | 0.885 | 1.002× | 0.822× | — |
| Binarytrees::Arena | 2.026 | 1.853 | 2.124 | 0.916× | 1.040× | clang |
| Binarytrees::Obj | 0.953 | 0.911 | 1.227 | 0.967× | 1.285× | — |
| Brainfuck::Array | 1.819 | 2.039 | 1.893 | 1.122× | 1.045× | — |
| Brainfuck::Recursion | 1.303 | 1.336 | 1.274 | 1.029× | 0.978× | — |
| CLBG::Fannkuchredux | 0.992 | 1.114 | 0.950 | 1.122× | 0.956× | — |
| CLBG::Mandelbrot | 1.146 | 1.162 | 1.147 | 1.014× | 1.000× | — |
| CLBG::Nbody | 0.753 | 0.717 | 0.734 | 0.953× | 0.975× | — |
| CLBG::Spectralnorm | 1.002 | 1.039 | 1.454 | 1.031× | 1.453× | — |
| CSV::Parse | 0.962 | 0.909 | 1.014 | 0.945× | 1.050× | — |
| Calculator::Ast | 0.913 | 0.905 | 0.891 | 0.988× | 0.977× | — |
| Calculator::Interpreter | 1.128 | 1.099 | 1.149 | 0.968× | 1.020× | — |
| Compress::ArithDecode | 1.015 | 1.125 | 1.657 | 1.108× | 1.630× | — |
| Compress::ArithEncode | 1.192 | 1.123 | 1.204 | 0.947× | 1.009× | — |
| Compress::BWTDecode | 1.423 | 1.416 | 1.423 | 0.993× | 1.003× | — |
| Compress::BWTEncode | 0.920 | 0.876 | 1.022 | 0.954× | 1.111× | — |
| Compress::HuffDecode | 0.429 | 0.808 | 0.426 | 1.864× | 1.005× | — |
| Compress::HuffEncode | 0.889 | 1.106 | 0.915 | 1.233× | 1.014× | — |
| Compress::LZWDecode | 0.652 | 0.667 | 0.643 | 1.025× | 0.983× | — |
| Compress::LZWEncode | 1.069 | 1.063 | 1.062 | 0.992× | 0.994× | — |
| Distance::Jaro | 1.357 | 1.371 | 1.493 | 1.010× | 1.098× | — |
| Distance::NGram | 1.329 | 1.359 | 1.273 | 1.023× | 0.956× | — |
| Etc::CacheSimulation | 0.923 | 0.894 | 0.915 | 0.969× | 0.992× | — |
| Etc::GameOfLife | 1.147 | 1.177 | 1.137 | 1.024× | 0.991× | — |
| Etc::LogParser | 0.517 | 1.302 | 0.487 | 2.514× | 0.946× | gcc |
| Etc::NeuralNet | 0.881 | 0.813 | 0.798 | 0.922× | 0.905× | — |
| Etc::Sieve | 2.440 | 3.160 | 2.370 | 1.297× | 0.971× | — |
| Etc::TextRaytracer | 0.725 | 0.726 | 0.940 | 0.999× | 1.296× | — |
| Etc::Words | 1.021 | 0.984 | 1.009 | 0.965× | 0.987× | gcc |
| Graph::AStar | 0.942 | 1.168 | 0.946 | 1.193× | 1.036× | — |
| Graph::BFS | 0.674 | 0.663 | 0.647 | 0.984× | 0.972× | — |
| Graph::DFS | 0.995 | 0.954 | 0.988 | 0.968× | 0.990× | — |
| Hash::CRC32 | 0.237 | 0.790 | 1.101 | 3.338× | 4.660× | — |
| Hash::SHA256 | 0.382 | 1.140 | 0.952 | 2.987× | 2.515× | — |
| Json::Generate | 0.994 | 0.990 | 0.999 | 0.997× | 1.006× | — |
| Json::ParseDom | 1.183 | 1.135 | 1.125 | 0.961× | 0.953× | — |
| Json::ParseMapping | 1.127 | 1.081 | 1.073 | 0.959× | 0.953× | — |
| Matmul::Single | 0.802 | 0.815 | 0.804 | 1.016× | 0.999× | — |
| Matmul::T16 | 1.647 | 1.645 | 1.651 | 0.996× | 1.004× | — |
| Matmul::T4 | 0.827 | 0.825 | 0.824 | 0.999× | 0.998× | — |
| Matmul::T8 | 0.865 | 0.861 | 0.865 | 0.994× | 0.998× | — |
| Maze::AStar | 0.983 | 0.879 | 0.859 | 0.895× | 0.877× | — |
| Maze::BFS | 0.748 | 0.748 | 0.748 | 0.997× | 1.003× | — |
| Maze::Generator | 1.074 | 1.344 | 1.169 | 1.270× | 1.139× | gcc, clang |
| Sort::Merge | 0.807 | 1.196 | 0.937 | 1.473× | 1.161× | — |
| Sort::Quick | 1.284 | 1.302 | 1.264 | 1.012× | 0.986× | — |
| Sort::Self | 1.305 | 1.224 | 1.246 | 0.936× | 0.956× | — |
| Template::Parse | 1.204 | 1.168 | 1.159 | 0.965× | 0.934× | clang |
| Template::Regex | 1.194 | 1.098 | 1.228 | 0.933× | 1.031× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.996×.
Compile clang A/A CPU ratio: 0.994×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.4 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52757045225)
