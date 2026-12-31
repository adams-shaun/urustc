# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 67.442s | 3.130× | 4.005× | 3.260s | 1.077× | 0.941× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 202.119s | 4.879× | 5.498× | 0.277s | 1.054× | 1.052× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 137.043s | 5.955× | 4.884× | 2.803s | 0.888× | 0.912× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.639s | 2.821× | 3.728× | 0.080s | 0.999× | 1.022× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 84.489s | 2.658× | 3.671× | 0.381s | 1.018× | 1.009× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 85.690s | 6.515× | 5.428× | 3.244s | 0.839× | 1.147× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 58.112s | 5.280× | 4.126× | 0.378s | 1.051× | 1.139× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 20.536s | 2.425× | 3.427× | 0.017s | 1.041× | 1.083× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.324s | 2.909× | 3.665× | 0.073s | 1.047× | 1.048× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 18.572s | 2.987× | 3.607× | 0.081s | 1.037× | 1.012× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 48.146s | 2.891× | 4.116× | 0.311s | 0.981× | 0.948× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.318s | 3.723× | 4.397× | 0.016s | 1.017× | 0.965× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 44.964s | 5.009× | 4.864× | 0.162s | 0.958× | 0.991× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 50.935s | 3.300× | 6.792× | 0.335s | 1.063× | 1.066× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 22.674s | 3.628× | 4.141× | 0.176s | 1.024× | 1.014× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 53.292s | 2.965× | 4.930× | 0.104s | 1.017× | 1.024× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 90.106s | 4.779× | 4.685× | 0.188s | 1.100× | 0.988× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.025× | 1.023×, 1.027× | 0.999× |
| clang | 1.017× | 1.015×, 1.019× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52806522475)
