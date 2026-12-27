# index-cpp benchmarks

Compiler checkout: `68bc9028afd923c4b448d6972bd7e06242006911` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.095× | 1.079× |
| Compile CPU | 6.635× | 5.317× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 304,530 | 235,256 |
| gcc | 540,112 | 280,921 | 486,088 |
| clang | 513,720 | 264,561 | 319,414 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.840 | 0.735 | 0.837 | 0.874× | 0.992× | — |
| Base64::Encode | 0.927 | 1.009 | 0.789 | 1.087× | 0.849× | — |
| Binarytrees::Arena | 1.986 | 1.892 | 2.018 | 0.998× | 1.005× | — |
| Binarytrees::Obj | 0.908 | 0.875 | 1.139 | 1.004× | 1.275× | clang |
| Brainfuck::Array | 1.686 | 1.656 | 1.704 | 0.982× | 1.014× | — |
| Brainfuck::Recursion | 1.152 | 1.208 | 1.422 | 1.058× | 1.237× | — |
| CLBG::Fannkuchredux | 0.858 | 0.962 | 0.833 | 1.121× | 0.961× | — |
| CLBG::Mandelbrot | 0.957 | 0.980 | 0.972 | 1.024× | 1.016× | — |
| CLBG::Nbody | 0.659 | 0.625 | 0.635 | 0.947× | 0.964× | — |
| CLBG::Spectralnorm | 0.898 | 0.939 | 1.318 | 1.046× | 1.469× | — |
| CSV::Parse | 0.806 | 0.782 | 0.922 | 0.973× | 1.146× | — |
| Calculator::Ast | 0.804 | 0.782 | 0.764 | 0.954× | 0.951× | gcc, clang |
| Calculator::Interpreter | 1.173 | 1.119 | 1.173 | 0.932× | 0.976× | gcc, clang |
| Compress::ArithDecode | 0.921 | 1.014 | 1.492 | 1.099× | 1.619× | — |
| Compress::ArithEncode | 1.022 | 0.999 | 1.075 | 0.979× | 1.051× | — |
| Compress::BWTDecode | 1.309 | 1.309 | 1.312 | 1.000× | 1.002× | — |
| Compress::BWTEncode | 0.796 | 0.779 | 0.927 | 0.979× | 1.163× | — |
| Compress::HuffDecode | 0.480 | 0.730 | 0.388 | 1.522× | 0.804× | — |
| Compress::HuffEncode | 0.783 | 0.932 | 0.833 | 1.190× | 1.059× | — |
| Compress::LZWDecode | 0.565 | 0.577 | 0.554 | 1.026× | 0.978× | — |
| Compress::LZWEncode | 0.957 | 0.948 | 0.954 | 0.993× | 0.991× | — |
| Distance::Jaro | 1.159 | 1.192 | 1.207 | 1.028× | 1.041× | — |
| Distance::NGram | 1.172 | 1.189 | 1.130 | 1.015× | 0.965× | — |
| Etc::CacheSimulation | 0.803 | 0.789 | 0.806 | 0.981× | 1.003× | — |
| Etc::GameOfLife | 1.119 | 1.133 | 1.105 | 1.014× | 0.998× | — |
| Etc::LogParser | 0.443 | 1.199 | 0.440 | 2.736× | 0.943× | — |
| Etc::NeuralNet | 0.788 | 0.728 | 0.710 | 0.922× | 0.905× | — |
| Etc::Sieve | 2.461 | 3.141 | 2.439 | 1.276× | 0.999× | — |
| Etc::TextRaytracer | 0.635 | 0.633 | 0.828 | 0.998× | 1.304× | — |
| Etc::Words | 0.916 | 0.896 | 0.913 | 0.973× | 0.990× | — |
| Graph::AStar | 0.972 | 1.188 | 0.985 | 1.239× | 0.970× | clang |
| Graph::BFS | 0.675 | 0.692 | 0.682 | 0.926× | 0.983× | gcc, clang |
| Graph::DFS | 0.996 | 0.960 | 0.954 | 1.020× | 0.939× | clang |
| Hash::CRC32 | 0.214 | 0.717 | 1.005 | 3.361× | 4.707× | — |
| Hash::SHA256 | 0.361 | 0.915 | 0.779 | 2.531× | 2.157× | — |
| Json::Generate | 0.857 | 0.865 | 0.859 | 1.013× | 1.001× | — |
| Json::ParseDom | 1.006 | 0.980 | 0.984 | 0.976× | 0.980× | — |
| Json::ParseMapping | 0.959 | 0.933 | 0.938 | 0.974× | 0.979× | — |
| Matmul::Single | 0.761 | 0.752 | 0.766 | 0.995× | 1.003× | — |
| Matmul::T16 | 1.635 | 1.631 | 1.626 | 1.001× | 1.000× | — |
| Matmul::T4 | 0.782 | 0.783 | 0.780 | 1.001× | 0.999× | — |
| Matmul::T8 | 0.835 | 0.849 | 0.834 | 1.011× | 1.002× | — |
| Maze::AStar | 0.928 | 0.865 | 0.865 | 0.940× | 0.960× | clang |
| Maze::BFS | 0.730 | 0.718 | 0.762 | 0.976× | 1.057× | gcc |
| Maze::Generator | 1.206 | 1.335 | 1.252 | 1.203× | 0.995× | gcc, clang |
| Sort::Merge | 0.735 | 1.058 | 0.850 | 1.439× | 1.155× | — |
| Sort::Quick | 1.112 | 1.147 | 1.124 | 1.032× | 1.011× | — |
| Sort::Self | 1.148 | 1.085 | 1.102 | 0.945× | 0.959× | — |
| Template::Parse | 1.103 | 1.063 | 1.122 | 0.962× | 1.028× | — |
| Template::Regex | 0.917 | 0.956 | 1.105 | 1.044× | 1.215× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.995×.
Compile clang A/A CPU ratio: 0.991×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52160933178)
