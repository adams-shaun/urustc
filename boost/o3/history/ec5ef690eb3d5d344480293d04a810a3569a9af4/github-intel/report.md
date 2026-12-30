# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 61.872s | 3.220× | 3.537× | 3.066s | 1.076× | 0.941× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 186.777s | 5.043× | 4.806× | 0.225s | 1.005× | 0.953× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 137.963s | 5.880× | 4.158× | 2.281s | 0.953× | 1.004× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 10.683s | 2.901× | 3.159× | 0.069s | 0.915× | 0.852× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 77.532s | 2.700× | 3.169× | 0.325s | 0.944× | 0.874× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 82.574s | 6.540× | 4.688× | 2.957s | 0.854× | 1.128× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 52.509s | 5.518× | 3.646× | 0.315s | 0.963× | 1.002× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 18.352s | 2.485× | 2.990× | 0.015s | 0.959× | 0.991× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 11.813s | 3.010× | 3.196× | 0.060s | 0.961× | 0.951× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 16.710s | 3.095× | 3.206× | 0.060s | 1.009× | 0.961× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 42.485s | 3.063× | 3.621× | 0.256s | 0.980× | 0.948× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 17.638s | 3.817× | 4.043× | 0.012s | 0.932× | 0.926× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 42.594s | 4.976× | 4.263× | 0.117s | 0.910× | 0.870× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 45.196s | 3.351× | 5.937× | 0.280s | 0.984× | 0.955× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 20.476s | 3.831× | 3.588× | 0.160s | 0.967× | 0.941× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 46.997s | 3.126× | 4.491× | 0.084s | 0.952× | 0.916× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 83.249s | 4.984× | 4.237× | 0.152s | 1.075× | 0.919× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.996×, 1.000× | 0.998× |
| clang | 1.015× | 1.012×, 1.017× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52742335248)
