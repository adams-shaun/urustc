# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 43.931s | 3.111× | 3.362× | 2.214s | 1.059× | 0.957× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 140.871s | 4.795× | 4.484× | 0.268s | 0.996× | 0.999× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 95.957s | 5.505× | 4.285× | 1.703s | 0.946× | 0.929× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.637s | 2.721× | 2.797× | 0.073s | 0.968× | 0.940× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 55.316s | 2.508× | 2.947× | 0.347s | 0.997× | 0.979× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 57.963s | 6.977× | 5.137× | 1.723s | 0.938× | 1.091× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 37.990s | 5.299× | 3.402× | 0.351s | 1.044× | 1.078× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 13.382s | 2.324× | 2.738× | 0.016s | 1.004× | 1.089× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.964s | 2.713× | 2.862× | 0.069s | 0.973× | 1.033× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 12.276s | 3.016× | 2.999× | 0.068s | 1.084× | 1.036× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 31.871s | 2.815× | 3.249× | 0.257s | 1.013× | 0.995× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 13.209s | 3.813× | 4.226× | 0.015s | 0.984× | 1.008× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 30.296s | 5.730× | 4.647× | 0.135s | 0.956× | 0.964× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 31.270s | 3.123× | 4.749× | 0.316s | 0.982× | 0.903× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.504s | 3.636× | 3.124× | 0.539s | 1.011× | 0.989× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 34.803s | 2.932× | 3.799× | 0.096s | 1.000× | 0.917× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 61.856s | 4.769× | 4.045× | 0.149s | 1.088× | 0.992× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.011×, 1.001× | 1.011× |
| clang | 0.993×† | 1.019×, 0.967× | 0.982× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52757045225)
