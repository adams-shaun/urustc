# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.626s | 3.409× | 3.649× | 2.289s | 1.093× | 0.935× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 126.910s | 5.452× | 5.026× | 0.182s | 1.074× | 1.029× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 104.957s | 5.638× | 3.991× | 1.983s | 1.012× | 1.007× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.149s | 3.000× | 3.177× | 0.055s | 0.989× | 0.897× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 52.204s | 2.788× | 3.187× | 0.264s | 0.990× | 0.895× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 61.405s | 6.659× | 4.614× | 1.910s | 0.912× | 1.135× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 37.073s | 5.562× | 3.524× | 0.270s | 0.975× | 1.003× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.698s | 2.460× | 2.829× | 0.013s | 0.948× | 0.954× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.136s | 3.015× | 3.076× | 0.050s | 0.978× | 0.920× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.893s | 3.049× | 3.044× | 0.049s | 1.027× | 0.898× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.837s | 2.928× | 3.349× | 0.205s | 0.956× | 0.921× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 13.130s | 3.836× | 3.844× | 0.011s | 0.887× | 0.804× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 29.612s | 5.382× | 4.406× | 0.090s | 0.922× | 0.867× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 30.573s | 3.247× | 5.457× | 0.240s | 0.980× | 0.891× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.519s | 3.729× | 3.307× | 0.141s | 0.964× | 0.864× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.693s | 3.071× | 4.128× | 0.074s | 0.925× | 0.807× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 61.364s | 4.973× | 4.036× | 0.118s | 1.016× | 0.855× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030× | 1.025×, 1.035× | 0.995× |
| clang | 1.045× | 1.044×, 1.046× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52015012447)
