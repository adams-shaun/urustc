# index-cpp benchmarks

Compiler checkout: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.107× | 1.075× |
| Compile CPU | 6.231× | 5.146× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,068 |
| gcc | 540,112 | 280,921 | 486,062 |
| clang | 513,720 | 264,561 | 319,240 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.980 | 0.851 | 0.935 | 0.877× | 0.949× | gcc |
| Base64::Encode | 1.109 | 1.119 | 0.903 | 1.008× | 0.814× | gcc |
| Binarytrees::Arena | 2.364 | 2.204 | 2.430 | 0.935× | 1.022× | gcc |
| Binarytrees::Obj | 1.147 | 1.099 | 1.571 | 0.958× | 1.369× | gcc |
| Brainfuck::Array | 1.853 | 2.128 | 1.933 | 1.141× | 1.040× | — |
| Brainfuck::Recursion | 1.335 | 1.363 | 1.291 | 1.023× | 0.965× | — |
| CLBG::Fannkuchredux | 1.020 | 1.169 | 0.970 | 1.136× | 0.950× | — |
| CLBG::Mandelbrot | 1.168 | 1.203 | 1.167 | 1.015× | 0.999× | — |
| CLBG::Nbody | 0.767 | 0.743 | 0.746 | 0.954× | 0.977× | — |
| CLBG::Spectralnorm | 1.020 | 1.076 | 1.477 | 1.059× | 1.448× | — |
| CSV::Parse | 0.990 | 0.947 | 1.031 | 0.954× | 1.037× | gcc |
| Calculator::Ast | 1.039 | 1.019 | 1.004 | 0.987× | 0.970× | clang |
| Calculator::Interpreter | 1.440 | 1.450 | 1.433 | 1.013× | 0.995× | clang |
| Compress::ArithDecode | 1.029 | 1.163 | 1.690 | 1.120× | 1.640× | gcc |
| Compress::ArithEncode | 1.200 | 1.162 | 1.232 | 0.953× | 1.026× | gcc |
| Compress::BWTDecode | 1.449 | 1.454 | 1.450 | 0.997× | 1.005× | — |
| Compress::BWTEncode | 0.937 | 0.897 | 1.039 | 0.951× | 1.106× | — |
| Compress::HuffDecode | 0.439 | 0.843 | 0.436 | 1.890× | 0.999× | — |
| Compress::HuffEncode | 0.908 | 1.126 | 0.929 | 1.249× | 1.031× | — |
| Compress::LZWDecode | 0.656 | 0.694 | 0.652 | 1.065× | 0.992× | gcc |
| Compress::LZWEncode | 1.081 | 1.100 | 1.082 | 1.011× | 1.004× | — |
| Distance::Jaro | 1.377 | 1.409 | 1.524 | 1.011× | 1.106× | — |
| Distance::NGram | 1.352 | 1.395 | 1.298 | 1.026× | 0.957× | — |
| Etc::CacheSimulation | 0.938 | 0.929 | 0.933 | 0.984× | 1.001× | — |
| Etc::GameOfLife | 1.167 | 1.205 | 1.155 | 1.029× | 0.998× | — |
| Etc::LogParser | 0.524 | 1.468 | 0.494 | 2.782× | 0.943× | gcc |
| Etc::NeuralNet | 0.898 | 0.841 | 0.815 | 0.933× | 0.904× | — |
| Etc::Sieve | 2.473 | 3.309 | 2.393 | 1.311× | 0.967× | — |
| Etc::TextRaytracer | 0.742 | 0.752 | 0.958 | 1.015× | 1.292× | — |
| Etc::Words | 1.036 | 1.019 | 1.020 | 0.988× | 0.991× | — |
| Graph::AStar | 1.093 | 1.293 | 1.115 | 1.186× | 1.013× | — |
| Graph::BFS | 0.947 | 0.964 | 0.948 | 1.016× | 1.008× | — |
| Graph::DFS | 1.091 | 1.056 | 1.076 | 0.965× | 0.989× | — |
| Hash::CRC32 | 0.241 | 0.812 | 1.121 | 3.317× | 4.667× | gcc |
| Hash::SHA256 | 0.392 | 1.175 | 0.967 | 2.970× | 2.490× | — |
| Json::Generate | 1.019 | 1.036 | 1.010 | 1.011× | 0.994× | — |
| Json::ParseDom | 1.216 | 1.183 | 1.142 | 0.969× | 0.940× | — |
| Json::ParseMapping | 1.151 | 1.129 | 1.091 | 0.970× | 0.947× | — |
| Matmul::Single | 0.826 | 0.843 | 0.819 | 1.018× | 0.987× | — |
| Matmul::T16 | 1.689 | 1.726 | 1.681 | 1.012× | 0.996× | — |
| Matmul::T4 | 0.853 | 0.857 | 0.847 | 1.003× | 0.996× | — |
| Matmul::T8 | 0.897 | 0.904 | 0.879 | 1.003× | 0.992× | gcc |
| Maze::AStar | 1.776 | 1.708 | 1.766 | 0.983× | 0.985× | clang |
| Maze::BFS | 0.879 | 0.896 | 0.913 | 1.083× | 1.009× | gcc, clang |
| Maze::Generator | 1.700 | 1.855 | 1.832 | 1.115× | 1.079× | gcc |
| Sort::Merge | 0.825 | 1.234 | 0.949 | 1.482× | 1.161× | — |
| Sort::Quick | 1.313 | 1.333 | 1.284 | 1.021× | 0.983× | — |
| Sort::Self | 1.336 | 1.255 | 1.261 | 0.932× | 0.955× | — |
| Template::Parse | 1.505 | 1.423 | 1.438 | 0.963× | 0.943× | gcc, clang |
| Template::Regex | 1.418 | 1.313 | 1.472 | 0.940× | 1.055× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.979×.
Compile clang A/A CPU ratio: 1.009×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52744780904)
