//! The processor that a crate is compiled for: `-C target-cpu` and
//! `-C target-feature`.

use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::isa::cpus::{self, Doubt, Refusal};
use urc_frontend_rust::isa::features::{Features, Table};

use super::platform::HOST;
use super::report;

/// Whether the C library is in the program: no processor's feature, though
/// `cfg` tells of it as one. It is the target's to say.
const STATIC_C: &str = "crt-static";

/// The target features of a crate's code for `platform`, whose command line
/// names processor `name` and has the words `changes` of
/// `-C target-feature`; and what is odd about them.
pub fn features(
    platform: Platform,
    name: Option<&str>,
    changes: &[String],
) -> Result<(Features, Vec<Doubt>), String> {
    let usual = Table::of(platform).usual();
    let set = match name {
        None if changes.is_empty() => return Ok((usual, Vec::new())),
        None => usual,
        Some("native") if platform == HOST => {
            native().ok_or("`-C target-cpu=native`: this computer's features are not known")?
        }
        Some("native") => {
            return Err(format!(
                "`-C target-cpu=native` is this computer's processor, which has no code for `{}`",
                platform.name()
            ));
        }
        Some(name) => cpus::processor(platform, name).ok_or_else(|| {
            let target = platform.name();
            format!("`-C target-cpu`: `{name}` is not a processor of target `{target}`")
        })?,
    };
    let mut words = Vec::with_capacity(changes.len());
    for word in changes {
        if word.get(1..) != Some(STATIC_C) {
            words.push(word.as_str());
        } else if !word.starts_with('+') && platform == Platform::Wasm32Wasi {
            return Err(format!(
                "`-C target-feature={word}` is not supported by urustc for `{}`",
                platform.name()
            ));
        }
    }
    cpus::changed(platform, set, &words).map_err(|refusal| {
        let target = platform.name();
        let needed = |name| {
            format!("target feature `{name}` must be enabled: all code for `{target}` uses it")
        };
        match refusal {
            Refusal::Unknown(name) => format!(
                "`-C target-feature`: `{name}` is not a feature of target `{target}` that Rust can set"
            ),
            Refusal::Needed(name) => needed(name),
            Refusal::Unsupported(name) => {
                format!("target feature `{name}` is not supported by urustc")
            }
            Refusal::Tied(one, other) => format!(
                "the target features {one}, {other} must all be either enabled or disabled together"
            ),
        }
    })
}

/// Warns of `doubts`: of an unstable feature unless `unstable` ones may be
/// used.
pub fn tell(doubts: &[Doubt], unstable: bool) {
    for doubt in doubts {
        match doubt {
            Doubt::Prefix(word) => report::warn(&format!(
                "ignoring feature with missing prefix in `-Ctarget-feature`: `{word}`"
            )),
            Doubt::Unstable(_) if unstable => {}
            Doubt::Unstable(name) => report::warn(&format!(
                "unstable feature specified for `-Ctarget-feature`: `{name}`"
            )),
        }
    }
}

/// Asks the processor about each feature by `$check`.
#[allow(unused_macros)]
macro_rules! detected {
    ($check:ident: $($name:tt)*) => {
        [$(($name, std::arch::$check!($name))),*]
    };
}

/// The features of the processor that this runs on.
fn native() -> Option<Features> {
    #[cfg(target_arch = "x86_64")]
    let known = detected!(is_x86_feature_detected:
        "adx" "aes" "avx" "avx2" "avx512bf16" "avx512bitalg" "avx512bw" "avx512cd" "avx512dq"
        "avx512f" "avx512fp16" "avx512ifma" "avx512vbmi" "avx512vbmi2" "avx512vl" "avx512vnni"
        "avx512vp2intersect" "avx512vpopcntdq" "avxifma" "avxneconvert" "avxvnni" "avxvnniint16"
        "avxvnniint8" "bmi1" "bmi2" "cmpxchg16b" "ermsb" "f16c" "fma" "fxsr" "gfni" "kl" "lzcnt" "movbe"
        "pclmulqdq" "popcnt" "rdrand" "rdseed" "rtm" "sha" "sha512" "sm3" "sm4" "sse3" "sse4.1"
        "sse4.2" "sse4a" "ssse3" "tbm" "vaes" "vpclmulqdq" "widekl" "xsave" "xsavec" "xsaveopt"
        "xsaves");
    #[cfg(target_arch = "aarch64")]
    let known = detected!(is_aarch64_feature_detected:
        "aes" "bf16" "bti" "crc" "dit" "dotprod" "dpb" "dpb2" "f32mm" "f64mm" "fcma" "fhm"
        "flagm" "fp16" "frintts" "i8mm" "jsconv" "lse" "mte" "paca" "pacg" "rand" "rcpc" "rcpc2"
        "rdm" "sb" "sha2" "sha3" "sm4" "ssbs" "sve" "sve2" "sve2-aes" "sve2-bitperm" "sve2-sha3"
        "sve2-sm4" "tme");
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        let table = Table::of(HOST);
        let own = known.iter().filter(|(_, has)| *has).map(|&(name, _)| name);
        Some(table.usual().union(table.set(own)))
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    None
}
