# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 45.244s | 3.284× | 3.385× | 2.378s | 1.096× | 0.906× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 130.153s | 5.533× | 5.039× | 0.182s | 1.107× | 1.054× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 101.569s | 5.854× | 4.345× | 1.726s | 0.998× | 1.056× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.313s | 2.925× | 3.167× | 0.054s | 0.954× | 0.994× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 54.395s | 2.748× | 3.194× | 0.261s | 1.019× | 0.998× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 60.596s | 6.987× | 4.754× | 1.943s | 0.951× | 1.113× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 38.792s | 5.526× | 3.489× | 0.265s | 1.043× | 1.029× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 13.402s | 2.438× | 2.820× | 0.012s | 1.061× | 1.073× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.658s | 2.926× | 3.021× | 0.054s | 1.002× | 0.953× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 12.651s | 2.921× | 2.985× | 0.051s | 1.018× | 0.942× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 31.050s | 2.878× | 3.275× | 0.203s | 1.003× | 0.953× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 13.338s | 3.928× | 3.972× | 0.010s | 1.028× | 0.881× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 30.319s | 5.525× | 4.476× | 0.091s | 0.961× | 0.908× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 31.287s | 3.329× | 5.428× | 0.236s | 1.065× | 0.949× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.900s | 3.730× | 3.368× | 0.136s | 1.040× | 1.004× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 35.803s | 3.027× | 4.220× | 0.074s | 1.008× | 0.996× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 63.362s | 4.986× | 4.180× | 0.118s | 1.083× | 0.974× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.023× | 1.034×, 1.013× | 0.989× |
| clang | 1.047× | 1.066×, 1.027× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52069929121)
