# index-cpp benchmarks

Compiler checkout: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.091× | 1.082× |
| Compile CPU | 6.385× | 5.161× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 234,998 |
| gcc | 540,112 | 280,921 | 486,098 |
| clang | 513,720 | 264,561 | 319,524 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.836 | 0.733 | 0.834 | 0.870× | 1.000× | — |
| Base64::Encode | 0.928 | 1.000 | 0.786 | 1.083× | 0.846× | — |
| Binarytrees::Arena | 1.971 | 2.003 | 1.921 | 0.975× | 1.030× | — |
| Binarytrees::Obj | 0.926 | 0.905 | 1.050 | 0.915× | 1.214× | clang |
| Brainfuck::Array | 1.567 | 1.656 | 1.703 | 1.058× | 1.084× | — |
| Brainfuck::Recursion | 1.184 | 1.203 | 1.421 | 1.012× | 1.208× | — |
| CLBG::Fannkuchredux | 0.867 | 0.964 | 0.843 | 1.105× | 0.979× | — |
| CLBG::Mandelbrot | 0.976 | 0.982 | 0.973 | 1.004× | 0.999× | — |
| CLBG::Nbody | 0.659 | 0.625 | 0.636 | 0.945× | 0.965× | — |
| CLBG::Spectralnorm | 0.904 | 0.940 | 1.319 | 1.038× | 1.460× | — |
| CSV::Parse | 0.845 | 0.780 | 0.924 | 0.928× | 1.098× | — |
| Calculator::Ast | 0.809 | 0.790 | 0.748 | 0.935× | 0.971× | gcc |
| Calculator::Interpreter | 1.228 | 1.144 | 1.153 | 0.922× | 0.994× | — |
| Compress::ArithDecode | 0.931 | 1.018 | 1.494 | 1.090× | 1.606× | — |
| Compress::ArithEncode | 1.047 | 1.003 | 1.076 | 0.954× | 1.026× | — |
| Compress::BWTDecode | 1.305 | 1.308 | 1.307 | 0.997× | 1.003× | — |
| Compress::BWTEncode | 0.791 | 0.778 | 0.921 | 0.980× | 1.168× | — |
| Compress::HuffDecode | 0.394 | 0.732 | 0.390 | 1.858× | 0.995× | clang |
| Compress::HuffEncode | 0.775 | 0.931 | 0.834 | 1.196× | 1.075× | — |
| Compress::LZWDecode | 0.562 | 0.575 | 0.548 | 1.030× | 0.979× | — |
| Compress::LZWEncode | 0.959 | 0.952 | 0.956 | 0.993× | 0.998× | — |
| Distance::Jaro | 1.163 | 1.196 | 1.208 | 1.025× | 1.038× | — |
| Distance::NGram | 1.170 | 1.195 | 1.130 | 1.016× | 0.967× | — |
| Etc::CacheSimulation | 0.812 | 0.790 | 0.804 | 0.972× | 0.991× | — |
| Etc::GameOfLife | 1.132 | 1.147 | 1.087 | 1.021× | 0.978× | gcc |
| Etc::LogParser | 0.460 | 1.187 | 0.437 | 2.699× | 0.952× | — |
| Etc::NeuralNet | 0.810 | 0.727 | 0.710 | 0.895× | 0.878× | — |
| Etc::Sieve | 2.455 | 3.132 | 2.397 | 1.290× | 0.985× | — |
| Etc::TextRaytracer | 0.634 | 0.633 | 0.828 | 0.999× | 1.308× | — |
| Etc::Words | 0.919 | 0.901 | 0.907 | 0.976× | 0.991× | — |
| Graph::AStar | 0.976 | 1.203 | 0.828 | 1.177× | 0.995× | gcc, clang |
| Graph::BFS | 0.683 | 0.688 | 0.619 | 0.872× | 0.983× | gcc, clang |
| Graph::DFS | 1.000 | 0.990 | 0.871 | 0.951× | 0.991× | gcc, clang |
| Hash::CRC32 | 0.214 | 0.718 | 1.006 | 3.353× | 4.721× | — |
| Hash::SHA256 | 0.361 | 0.917 | 0.779 | 2.536× | 2.161× | — |
| Json::Generate | 0.854 | 0.864 | 0.857 | 1.012× | 1.002× | — |
| Json::ParseDom | 1.019 | 0.978 | 0.975 | 0.957× | 0.961× | — |
| Json::ParseMapping | 0.970 | 0.929 | 0.929 | 0.956× | 0.961× | — |
| Matmul::Single | 0.763 | 0.760 | 0.762 | 0.994× | 0.994× | — |
| Matmul::T16 | 1.744 | 1.766 | 1.754 | 1.013× | 0.995× | — |
| Matmul::T4 | 0.791 | 0.789 | 0.784 | 0.997× | 0.994× | — |
| Matmul::T8 | 0.869 | 0.863 | 0.870 | 0.998× | 1.013× | — |
| Maze::AStar | 1.095 | 1.176 | 0.839 | 1.115× | 0.876× | gcc |
| Maze::BFS | 0.722 | 0.728 | 0.749 | 1.017× | 1.052× | — |
| Maze::Generator | 1.206 | 1.552 | 1.117 | 1.163× | 1.120× | gcc, clang |
| Sort::Merge | 0.736 | 1.056 | 0.849 | 1.435× | 1.155× | — |
| Sort::Quick | 1.101 | 1.147 | 1.124 | 1.041× | 1.022× | — |
| Sort::Self | 1.155 | 1.086 | 1.102 | 0.938× | 0.955× | — |
| Template::Parse | 1.165 | 1.062 | 1.089 | 0.917× | 0.954× | — |
| Template::Regex | 0.932 | 0.956 | 1.091 | 1.028× | 1.187× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.001×.
Compile clang A/A CPU ratio: 1.000×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.5 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52801906385)
