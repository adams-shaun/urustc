# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 55.166s | 3.517× | 3.644× | 3.072s | 1.083× | 0.929× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 170.935s | 5.429× | 4.908× | 0.223s | 1.092× | 1.000× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 133.057s | 5.895× | 4.252× | 2.421s | 0.922× | 0.985× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 9.567s | 3.042× | 3.198× | 0.065s | 1.004× | 0.965× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 70.512s | 2.819× | 3.200× | 0.323s | 0.989× | 0.951× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 78.845s | 6.700× | 4.723× | 2.836s | 0.942× | 1.116× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 49.567s | 5.619× | 3.559× | 0.322s | 1.005× | 1.056× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 16.964s | 2.544× | 2.932× | 0.015s | 1.031× | 1.089× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 11.089s | 3.005× | 3.088× | 0.063s | 0.991× | 0.991× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 15.511s | 3.160× | 3.182× | 0.062s | 1.016× | 0.975× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 39.531s | 3.048× | 3.449× | 0.253s | 0.988× | 0.980× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 16.858s | 3.867× | 4.047× | 0.013s | 0.944× | 0.950× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 37.970s | 5.458× | 4.552× | 0.115s | 0.956× | 0.912× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 41.852s | 3.250× | 5.531× | 0.298s | 0.975× | 0.973× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 19.215s | 3.824× | 3.471× | 0.159s | 0.993× | 0.984× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 43.844s | 3.127× | 4.272× | 0.090s | 0.967× | 0.921× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 80.889s | 5.015× | 4.187× | 0.149s | 1.054× | 0.953× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.009×, 1.011× | 1.002× |
| clang | 1.029× | 1.029×, 1.029× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52452491253)
