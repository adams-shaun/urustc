# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.916s | 3.421× | 3.628× | 2.282s | 1.097× | 0.937× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 123.204s | 5.682× | 5.096× | 0.176s | 1.111× | 0.961× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 100.289s | 5.928× | 4.182× | 1.985s | 1.011× | 1.021× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.034s | 3.060× | 3.193× | 0.053s | 1.012× | 0.830× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.151s | 2.850× | 3.244× | 0.254s | 1.017× | 0.884× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 59.597s | 6.827× | 4.752× | 1.938s | 0.900× | 1.052× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.019s | 5.625× | 3.608× | 0.252s | 0.968× | 0.982× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.952s | 2.554× | 3.044× | 0.011s | 1.024× | 1.056× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.934s | 3.014× | 3.168× | 0.050s | 0.959× | 0.920× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.288s | 3.120× | 3.262× | 0.045s | 0.989× | 0.996× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.479s | 3.005× | 3.553× | 0.195s | 0.964× | 0.982× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.591s | 3.870× | 4.165× | 0.009s | 0.978× | 1.076× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.853s | 5.548× | 4.834× | 0.083s | 0.953× | 0.952× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.258s | 3.299× | 5.817× | 0.222s | 0.986× | 1.029× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.888s | 3.820× | 3.549× | 0.130s | 1.016× | 1.008× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 32.290s | 3.153× | 4.405× | 0.068s | 0.962× | 0.934× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 58.901s | 5.119× | 4.278× | 0.110s | 1.070× | 0.925× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.027× | 1.026×, 1.027× | 0.994× |
| clang | 1.040× | 1.039×, 1.041× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52540867917)
