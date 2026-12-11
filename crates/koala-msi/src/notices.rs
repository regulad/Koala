//! Third-party notices: the licenses of the code built into Koala's
//! programs that isn't its own, which the package installs as
//! `THIRD-PARTY-NOTICES.txt` beside them, as Warlock's and ChronoTV's do, and
//! the tray's About window shows (`koala::tray::about`). fe-msi-kit's
//! `notices` writes them, as the package is built.
//!
//! **The crates** linked into the programs and the camera's media source
//! ([`SHIPPED`]). The kit has cargo-about read each crate's license from its
//! own files, so `cargo-about` has to be on `PATH`. `about.toml`, in the
//! root, is its configuration: the licenses Koala accepts, which are
//! `deny.toml`'s, and where a crate's license is when cargo-about doesn't find
//! it, or takes what isn't a license for one: opusic-sys compiles libopus in,
//! whose license (`opus/COPYING`) is the crate's own `LICENSE` again (0.7.6),
//! and whose shortest sources cargo-about would take whole. Koala's own
//! crates aren't third parties, and what only builds or tests it isn't built
//! in.
//!
//! **FFmpeg** ([`ffmpeg`]), whose DLLs the package installs beside the
//! programs: BtbN's LGPL build, which `tools/ffmpeg.ps1` fetches into
//! `third_party/ffmpeg`, the build's name in its `BUILD` and its license in
//! its `LICENSE.txt`.

use std::path::{Path, PathBuf};

use fe_msi_kit::Result;
use fe_msi_kit::notices as kit;

/// The file's name, as installed, and as the About window reads it.
pub const FILE: &str = "THIRD-PARTY-NOTICES.txt";

/// cargo-about's configuration, in the root.
const CONFIG: &str = "about.toml";

/// The crates whose binaries the package installs: `koala`'s programs,
/// `koala.exe` and `koala-tray.exe`, and the camera's media source,
/// `koala_vcam_source.dll`.
const SHIPPED: [&str; 2] = ["crates/koala/Cargo.toml", "crates/koala-vcam-source/Cargo.toml"];

/// What the list opens with.
const INTRO: &str = "\
Koala's programs and its virtual camera are built with the following
free software: Rust crates, each taken under the license its entry names
first, and FFmpeg, whose libraries are installed beside the programs.
Each license follows, by number, after the list. Koala's own license is
in LICENSE.md.";

/// FFmpeg's folder, as `tools/ffmpeg.ps1` fills it.
const FFMPEG: &str = "third_party/ffmpeg";

/// FFmpeg: BtbN's LGPL build, which is LGPL version 3 (`tools/ffmpeg.ps1`).
fn ffmpeg(root: &Path) -> Result<kit::Component> {
    let read = |file: &str| {
        std::fs::read_to_string(root.join(FFMPEG).join(file))
            .map_err(|e| format!("{FFMPEG}/{file}: {e} (run tools/ffmpeg.ps1)"))
    };
    Ok(kit::Component {
        name: "FFmpeg".into(),
        version: read("BUILD")?.trim().to_owned(),
        license: "LGPL-3.0-or-later".into(),
        source: "https://ffmpeg.org (this build: https://github.com/BtbN/FFmpeg-Builds)".into(),
        text: read("LICENSE.txt")?,
        text_from: Some(format!("{FFMPEG}/LICENSE.txt")),
    })
}

/// The crates that have no license file, whose text is the SPDX license
/// list's own: ffmpeg-next's `ffmpeg-sys-next` states the WTFPL in its
/// manifest, and has no file of it, in the crate (9.0.1) or in its
/// repository at the commit it was published from (`zmwangx/rust-ffmpeg-sys`
/// at `ba293c6`, read 2026-12-11). The WTFPL asks for no notice to be kept.
const WITHOUT_FILES: [&str; 1] = ["ffmpeg-sys-next"];

/// The notices, as installed: the crates, then FFmpeg.
pub fn generate(root: &Path) -> Result<String> {
    let manifests: Vec<PathBuf> = SHIPPED.iter().map(|m| root.join(m)).collect();
    kit::generate(&kit::Notices {
        title: "Third-party software in Koala",
        intro: INTRO,
        manifests: &manifests,
        config: &root.join(CONFIG),
        components: &[ffmpeg(root)?],
        without_files: &WITHOUT_FILES,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::process::Command;
    use std::sync::OnceLock;

    use super::*;

    fn root() -> PathBuf {
        crate::root().unwrap()
    }

    /// The notices, written once for every test: cargo-about takes a while.
    fn notices() -> &'static str {
        static NOTICES: OnceLock<String> = OnceLock::new();
        NOTICES.get_or_init(|| generate(&root()).unwrap())
    }

    /// What the notices list: each entry's first line, its name and version.
    fn listed(notices: &str) -> BTreeSet<String> {
        let lines: Vec<&str> = notices.lines().collect();
        lines.windows(2).filter(|w| w[1].starts_with("  License: ")).map(|w| w[0].to_owned()).collect()
    }

    /// The third-party crates linked into what the package installs, as
    /// `cargo tree` has them, each as its name and version: the normal
    /// dependencies on Windows of `packages`, without Koala's own, which
    /// `cargo tree` gives with their folders.
    fn linked_crates(packages: &[&str]) -> BTreeSet<String> {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let out = Command::new(cargo)
            .current_dir(root())
            .args(["tree", "--locked"])
            .args(packages.iter().flat_map(|p| ["-p", p]))
            .args(["--target", "x86_64-pc-windows-msvc", "-e", "normal", "--prefix", "none", "-f", "{p}"])
            .output()
            .unwrap();
        assert!(out.status.success(), "cargo tree: {}", String::from_utf8_lossy(&out.stderr));
        let mut crates = BTreeSet::new();
        for line in String::from_utf8(out.stdout).unwrap().lines() {
            // `name v1.2.3`, then `(<folder>)` for a crate of the
            // workspace, `(<URL>)` for one from git, `(proc-macro)`, or
            // `(*)` for one given before.
            let mut words = line.split_whitespace();
            let (Some(name), Some(version)) = (words.next(), words.next()) else { continue };
            let own = words.next().is_some_and(|w| w != "(*)" && w != "(proc-macro)" && !w.contains("://"));
            if !own {
                crates.insert(format!("{name} {}", version.trim_start_matches('v')));
            }
        }
        crates
    }

    /// The licenses in the array that `opening` opens, a line for each, in
    /// order.
    fn licenses(file: &str, opening: &str) -> Vec<String> {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        let mut lines = text.lines().skip_while(|l| *l != opening).skip(1);
        let list: Vec<String> = lines
            .by_ref()
            .take_while(|l| *l != "]")
            .map(str::trim)
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.trim_end_matches(',').trim_matches('"').to_owned())
            .collect();
        assert!(!list.is_empty(), "{file}: no `{opening}`");
        list
    }

    /// Every crate linked into the programs and the media source has its
    /// notice, and so does FFmpeg: nothing missing, and nothing else, so
    /// neither Koala's own crates nor what only builds them.
    #[test]
    fn every_linked_crate_has_a_notice() {
        let crates = linked_crates(&["koala", "koala-vcam-source"]);
        assert!(!crates.iter().any(|c| c.starts_with("koala")), "{crates:?}");
        // The programs call Windows through these, and Warlock through its
        // client; the camera is win-vcam-rs's.
        for name in ["windows-sys ", "windows-reactor ", "warlock-client ", "win-vcam-source "] {
            assert!(crates.iter().any(|c| c.starts_with(name)), "no {name}in {crates:?}");
        }
        let mut expected = crates;
        expected.insert(format!("FFmpeg {}", ffmpeg(&root()).unwrap().version));
        assert_eq!(listed(notices()), expected);
    }

    /// FFmpeg's entry: the LGPL, which its build names, with its text.
    #[test]
    fn the_ffmpeg_notice_is_its_builds() {
        let ffmpeg = ffmpeg(&root()).unwrap();
        assert!(ffmpeg.version.contains("-lgpl-"), "{}", ffmpeg.version);
        assert!(ffmpeg.text.contains("GNU LESSER GENERAL PUBLIC LICENSE"));
        let notices = notices();
        let at = notices.find(&format!("\nFFmpeg {}\n", ffmpeg.version)).expect("no FFmpeg");
        let entry: Vec<&str> = notices[at + 1..].lines().take(4).collect();
        assert_eq!(entry[1], "  License: LGPL-3.0-or-later");
        assert!(entry[3].ends_with(&format!("], from {FFMPEG}/LICENSE.txt")), "{entry:?}");
    }

    /// No text is a template nobody filled in, which would name nobody. The
    /// kit refuses one; this is the same check, on what it wrote.
    #[test]
    fn no_text_is_a_template() {
        assert_eq!(kit::placeholder(notices()), None);
    }

    /// No text is a C source file that cargo-about took whole for the
    /// license at its head, as it took libopus's shortest (`about.toml`,
    /// opusic-sys's clarification).
    #[test]
    fn no_text_is_source_code() {
        let code: Vec<&str> = notices().lines().filter(|l| l.starts_with("#include") || l.starts_with("#if")).collect();
        assert!(code.is_empty(), "{code:?}");
    }

    /// `about.toml` accepts the licenses `deny.toml` allows, no more and no
    /// fewer, with MIT first: a crate that offers a choice is taken under
    /// the first of them it offers, and cargo-about doesn't carry the NOTICE
    /// file Apache-2.0 would ask for.
    #[test]
    fn cargo_about_accepts_what_cargo_deny_allows() {
        let accepted = licenses(CONFIG, "accepted = [");
        let allowed = licenses("deny.toml", "allow = [");
        assert_eq!(accepted[0], "MIT");
        assert_eq!(accepted.iter().collect::<BTreeSet<_>>(), allowed.iter().collect::<BTreeSet<_>>());
        // Neither names one twice.
        assert_eq!(accepted.len(), allowed.len());
    }

    /// The About window reads the notices by the name they're installed
    /// under.
    #[test]
    fn the_about_window_reads_the_installed_file() {
        let about = std::fs::read_to_string(root().join("crates/koala/src/tray/about.rs")).unwrap();
        assert!(about.contains(&format!("\"{FILE}\"")), "about.rs doesn't name {FILE}");
    }
}
