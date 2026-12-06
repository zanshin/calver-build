//! Build-script helper that emits a CalVer version for the crate being built.
//!
//! Format: `YYYY.MM.N (build: #####)`
//! - `YYYY.MM` comes from the HEAD commit's date (UTC), so a given commit
//!   always produces the same version no matter when it is built.
//! - `N` is the number of commits since the start of that month.
//! - `#####` is the total commit count (`git rev-list --count HEAD`).
//!
//! Usage, in a crate's `build.rs`:
//!
//! ```ignore
//! fn main() { calver_build::emit(); }
//! ```
//!
//! Then in the crate's code:
//!
//! ```ignore
//! println!("{}", env!("APP_VERSION_FULL")); // 2026.12.18 (build: 01234)
//! ```

use std::process::Command;

/// The pieces of a computed version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// `YYYY.MM` of the HEAD commit (UTC).
    pub year_month: String,
    /// Commits since the start of HEAD's month.
    pub monthly: u32,
    /// Total commits reachable from HEAD.
    pub build: u32,
    /// Short commit hash of HEAD.
    pub hash: String,
}

impl Version {
    /// `YYYY.MM.N`, e.g. `2026.12.18`.
    pub fn short(&self) -> String {
        format!("{}.{}", self.year_month, self.monthly)
    }

    /// `YYYY.MM.N (build: #####)`, e.g. `2026.12.18 (build: 01234)`.
    pub fn full(&self) -> String {
        format!("{} (build: {:05})", self.short(), self.build)
    }
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .env("TZ", "UTC")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

/// Compute the version from the git repository containing the current
/// directory. Returns `None` when not in a git repo (e.g. a source tarball).
pub fn compute() -> Option<Version> {
    let year_month = git(&[
        "log",
        "-1",
        "--format=%cd",
        "--date=format-local:%Y.%m",
        "HEAD",
    ])?;
    let month_start = git(&[
        "log",
        "-1",
        "--format=%cd",
        "--date=format-local:%Y-%m-01T00:00:00Z",
        "HEAD",
    ])?;
    let monthly = git(&[
        "rev-list",
        "--count",
        &format!("--since={month_start}"),
        "HEAD",
    ])?
    .parse()
    .ok()?;
    let build = git(&["rev-list", "--count", "HEAD"])?.parse().ok()?;
    let hash = git(&["rev-parse", "--short", "HEAD"])?;
    Some(Version {
        year_month,
        monthly,
        build,
        hash,
    })
}

/// Call from `build.rs`. Sets these compile-time environment variables:
///
/// - `APP_VERSION`      — `2026.12.18`
/// - `APP_BUILD`        — `01234`
/// - `APP_VERSION_FULL` — `2026.12.18 (build: 01234)`
/// - `APP_COMMIT`       — short hash, e.g. `a3f9c21`
///
/// Outside a git repo, all of them are set to `unknown`.
pub fn emit() {
    match compute() {
        Some(v) => {
            println!("cargo:rustc-env=APP_VERSION={}", v.short());
            println!("cargo:rustc-env=APP_BUILD={:05}", v.build);
            println!("cargo:rustc-env=APP_VERSION_FULL={}", v.full());
            println!("cargo:rustc-env=APP_COMMIT={}", v.hash);
        }
        None => {
            for key in ["APP_VERSION", "APP_BUILD", "APP_VERSION_FULL", "APP_COMMIT"] {
                println!("cargo:rustc-env={key}=unknown");
            }
        }
    }

    // Rebuild when HEAD moves. Under jj (colocated), HEAD is detached and
    // holds the commit hash, so HEAD itself changes whenever @- changes.
    // With plain git on a branch, HEAD just names the branch, so also watch
    // the branch's ref file (and packed-refs, where refs can end up).
    if let Some(git_dir) = git(&["rev-parse", "--absolute-git-dir"]) {
        println!("cargo:rerun-if-changed={git_dir}/HEAD");
        if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]) {
            println!("cargo:rerun-if-changed={git_dir}/{r}");
            // Only watch files that exist: Cargo reruns every build otherwise.
            let packed = format!("{git_dir}/packed-refs");
            if std::path::Path::new(&packed).exists() {
                println!("cargo:rerun-if-changed={packed}");
            }
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
}
