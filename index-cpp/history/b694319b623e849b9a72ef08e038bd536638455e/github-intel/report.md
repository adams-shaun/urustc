# index-cpp benchmarks

Compiler checkout: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.073× | 1.082× |
| Compile CPU | 6.352× | 5.093× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,030 |
| gcc | 540,112 | 280,921 | 486,072 |
| clang | 513,720 | 264,561 | 319,340 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.836 | 0.731 | 0.836 | 0.874× | 0.999× | — |
| Base64::Encode | 0.964 | 1.000 | 0.788 | 1.032× | 0.826× | — |
| Binarytrees::Arena | 1.940 | 1.853 | 1.950 | 0.935× | 1.020× | gcc |
| Binarytrees::Obj | 0.911 | 0.818 | 1.090 | 0.895× | 1.238× | — |
| Brainfuck::Array | 1.572 | 1.659 | 1.706 | 1.052× | 1.086× | — |
| Brainfuck::Recursion | 1.183 | 1.198 | 1.422 | 1.019× | 1.202× | — |
| CLBG::Fannkuchredux | 0.871 | 0.962 | 0.833 | 1.117× | 0.958× | gcc |
| CLBG::Mandelbrot | 0.974 | 0.980 | 0.972 | 1.006× | 1.001× | — |
| CLBG::Nbody | 0.659 | 0.625 | 0.636 | 0.947× | 0.967× | — |
| CLBG::Spectralnorm | 0.903 | 0.938 | 1.319 | 1.039× | 1.462× | — |
| CSV::Parse | 0.841 | 0.780 | 0.923 | 0.927× | 1.097× | — |
| Calculator::Ast | 0.797 | 0.764 | 0.754 | 0.949× | 0.967× | — |
| Calculator::Interpreter | 1.145 | 1.078 | 1.151 | 0.922× | 1.005× | clang |
| Compress::ArithDecode | 0.931 | 1.013 | 1.494 | 1.089× | 1.603× | — |
| Compress::ArithEncode | 1.052 | 0.998 | 1.076 | 0.948× | 1.026× | — |
| Compress::BWTDecode | 1.305 | 1.303 | 1.305 | 0.999× | 1.002× | — |
| Compress::BWTEncode | 0.789 | 0.776 | 0.922 | 0.985× | 1.168× | — |
| Compress::HuffDecode | 0.394 | 0.728 | 0.390 | 1.847× | 0.981× | — |
| Compress::HuffEncode | 0.770 | 0.930 | 0.835 | 1.199× | 1.080× | — |
| Compress::LZWDecode | 0.558 | 0.567 | 0.552 | 1.008× | 0.982× | — |
| Compress::LZWEncode | 0.956 | 0.946 | 0.954 | 0.987× | 0.998× | — |
| Distance::Jaro | 1.161 | 1.190 | 1.206 | 1.024× | 1.040× | — |
| Distance::NGram | 1.167 | 1.188 | 1.129 | 1.018× | 0.967× | — |
| Etc::CacheSimulation | 0.810 | 0.788 | 0.805 | 0.972× | 0.994× | — |
| Etc::GameOfLife | 1.151 | 1.105 | 1.090 | 0.959× | 0.944× | gcc, clang |
| Etc::LogParser | 0.457 | 1.183 | 0.441 | 2.620× | 0.966× | — |
| Etc::NeuralNet | 0.810 | 0.726 | 0.710 | 0.899× | 0.877× | — |
| Etc::Sieve | 2.440 | 3.091 | 2.379 | 1.270× | 0.970× | clang |
| Etc::TextRaytracer | 0.633 | 0.633 | 0.829 | 1.002× | 1.311× | — |
| Etc::Words | 0.921 | 0.892 | 0.907 | 0.973× | 0.984× | — |
| Graph::AStar | 0.839 | 0.987 | 0.907 | 1.073× | 1.112× | gcc |
| Graph::BFS | 0.655 | 0.613 | 0.625 | 0.915× | 0.970× | — |
| Graph::DFS | 0.888 | 0.809 | 0.872 | 0.860× | 0.987× | — |
| Hash::CRC32 | 0.213 | 0.718 | 1.006 | 3.361× | 4.714× | — |
| Hash::SHA256 | 0.361 | 0.915 | 0.779 | 2.536× | 2.159× | — |
| Json::Generate | 0.852 | 0.859 | 0.855 | 1.017× | 1.002× | — |
| Json::ParseDom | 1.016 | 0.970 | 0.973 | 0.954× | 0.959× | — |
| Json::ParseMapping | 0.968 | 0.923 | 0.927 | 0.953× | 0.960× | — |
| Matmul::Single | 0.758 | 0.754 | 0.760 | 0.986× | 1.003× | — |
| Matmul::T16 | 1.661 | 1.662 | 1.650 | 1.001× | 0.998× | — |
| Matmul::T4 | 0.782 | 0.778 | 0.776 | 0.995× | 0.992× | — |
| Matmul::T8 | 0.849 | 0.863 | 0.859 | 1.036× | 1.010× | clang |
| Maze::AStar | 0.968 | 0.845 | 0.837 | 0.892× | 0.872× | clang |
| Maze::BFS | 0.712 | 0.702 | 0.740 | 0.984× | 1.041× | clang |
| Maze::Generator | 1.075 | 1.168 | 1.249 | 0.989× | 1.111× | gcc, clang |
| Sort::Merge | 0.735 | 1.057 | 0.848 | 1.438× | 1.154× | — |
| Sort::Quick | 1.100 | 1.147 | 1.124 | 1.042× | 1.022× | — |
| Sort::Self | 1.154 | 1.084 | 1.102 | 0.939× | 0.955× | — |
| Template::Parse | 1.147 | 1.026 | 1.075 | 0.890× | 0.953× | gcc, clang |
| Template::Regex | 0.921 | 0.944 | 1.091 | 1.026× | 1.184× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.992×.
Compile clang A/A CPU ratio: 1.000×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.5 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52806522475)
