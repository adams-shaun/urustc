# index-cpp benchmarks

Compiler checkout: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.090× | 1.077× |
| Compile CPU | 6.370× | 5.177× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,052 |
| gcc | 540,112 | 280,921 | 486,078 |
| clang | 513,720 | 264,561 | 319,184 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.841 | 0.736 | 0.839 | 0.874× | 0.999× | — |
| Base64::Encode | 0.927 | 1.010 | 0.800 | 1.097× | 0.859× | — |
| Binarytrees::Arena | 2.085 | 2.061 | 2.072 | 0.985× | 1.014× | gcc |
| Binarytrees::Obj | 0.994 | 0.892 | 1.195 | 0.887× | 1.256× | gcc |
| Brainfuck::Array | 1.574 | 1.659 | 1.718 | 1.050× | 1.087× | — |
| Brainfuck::Recursion | 1.185 | 1.208 | 1.430 | 1.020× | 1.210× | — |
| CLBG::Fannkuchredux | 0.871 | 0.970 | 0.846 | 1.118× | 0.963× | — |
| CLBG::Mandelbrot | 0.977 | 0.985 | 0.978 | 1.010× | 0.999× | — |
| CLBG::Nbody | 0.663 | 0.627 | 0.639 | 0.950× | 0.962× | — |
| CLBG::Spectralnorm | 0.906 | 0.944 | 1.325 | 1.041× | 1.457× | — |
| CSV::Parse | 0.845 | 0.785 | 0.929 | 0.929× | 1.095× | — |
| Calculator::Ast | 0.845 | 0.809 | 0.804 | 0.930× | 0.950× | — |
| Calculator::Interpreter | 1.192 | 1.183 | 1.178 | 0.927× | 1.008× | gcc, clang |
| Compress::ArithDecode | 0.937 | 1.016 | 1.498 | 1.085× | 1.596× | — |
| Compress::ArithEncode | 1.052 | 1.002 | 1.079 | 0.946× | 1.025× | — |
| Compress::BWTDecode | 1.311 | 1.312 | 1.315 | 1.003× | 1.002× | — |
| Compress::BWTEncode | 0.793 | 0.784 | 0.925 | 0.996× | 1.166× | — |
| Compress::HuffDecode | 0.396 | 0.730 | 0.392 | 1.847× | 0.980× | — |
| Compress::HuffEncode | 0.778 | 0.931 | 0.837 | 1.198× | 1.074× | gcc |
| Compress::LZWDecode | 0.565 | 0.575 | 0.552 | 1.025× | 0.977× | gcc |
| Compress::LZWEncode | 0.964 | 0.948 | 0.956 | 0.983× | 0.992× | — |
| Distance::Jaro | 1.171 | 1.195 | 1.215 | 1.025× | 1.037× | — |
| Distance::NGram | 1.174 | 1.192 | 1.133 | 1.017× | 0.963× | clang |
| Etc::CacheSimulation | 0.815 | 0.794 | 0.810 | 0.974× | 0.991× | — |
| Etc::GameOfLife | 1.116 | 1.143 | 1.094 | 1.034× | 0.993× | — |
| Etc::LogParser | 0.460 | 1.212 | 0.441 | 2.620× | 0.959× | gcc |
| Etc::NeuralNet | 0.811 | 0.732 | 0.714 | 0.902× | 0.882× | — |
| Etc::Sieve | 2.434 | 3.159 | 2.399 | 1.301× | 0.988× | — |
| Etc::TextRaytracer | 0.637 | 0.637 | 0.833 | 1.004× | 1.310× | — |
| Etc::Words | 0.925 | 0.897 | 0.921 | 0.964× | 0.989× | — |
| Graph::AStar | 1.008 | 1.210 | 1.013 | 1.196× | 1.025× | clang |
| Graph::BFS | 0.861 | 0.870 | 0.744 | 0.998× | 0.848× | gcc, clang |
| Graph::DFS | 1.046 | 0.994 | 0.994 | 0.949× | 0.955× | clang |
| Hash::CRC32 | 0.215 | 0.720 | 1.010 | 3.360× | 4.703× | — |
| Hash::SHA256 | 0.362 | 0.918 | 0.782 | 2.544× | 2.158× | — |
| Json::Generate | 0.855 | 0.866 | 0.859 | 1.017× | 1.002× | — |
| Json::ParseDom | 1.020 | 0.980 | 0.978 | 0.959× | 0.956× | — |
| Json::ParseMapping | 0.970 | 0.933 | 0.933 | 0.956× | 0.959× | — |
| Matmul::Single | 0.768 | 0.764 | 0.768 | 0.992× | 1.011× | — |
| Matmul::T16 | 1.629 | 1.634 | 1.615 | 1.004× | 1.000× | — |
| Matmul::T4 | 0.780 | 0.777 | 0.778 | 0.996× | 0.997× | — |
| Matmul::T8 | 0.837 | 0.834 | 0.837 | 1.002× | 1.011× | — |
| Maze::AStar | 1.116 | 0.987 | 0.927 | 0.919× | 0.819× | gcc, clang |
| Maze::BFS | 0.724 | 0.728 | 0.755 | 0.980× | 1.046× | gcc |
| Maze::Generator | 1.326 | 1.627 | 1.583 | 1.191× | 1.147× | gcc, clang |
| Sort::Merge | 0.740 | 1.063 | 0.854 | 1.437× | 1.154× | — |
| Sort::Quick | 1.105 | 1.155 | 1.130 | 1.046× | 1.018× | — |
| Sort::Self | 1.162 | 1.091 | 1.108 | 0.942× | 0.953× | — |
| Template::Parse | 1.163 | 1.073 | 1.108 | 0.902× | 0.947× | gcc |
| Template::Regex | 0.935 | 0.972 | 1.103 | 1.037× | 1.185× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.999×.
Compile clang A/A CPU ratio: 0.988×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52746381823)
