//! `cargo xtask bundle orb-plugin [--release | --profile P] [--target T]`: the plugin's
//! OpenRB-338.vst3 under `target/bundled/` (task-197; `docs/plugin.md`
//! section 7).
//!
//! `cargo xtask au [--release | --profile P] [--target T]` (macOS): the Audio Units,
//! OpenRB-338.component under `target/bundled/` (task-366; `docs/plugin.md` section 15).
//!
//! nice-plug-xtask's own entry point looks for the workspace root as the topmost ancestor
//! directory that has a `Cargo.toml`, which is the wrong one in a checkout inside another (the
//! git worktrees under `.claude/worktrees/`); this one starts at this crate's parent and calls
//! its `build` and `bundle` from there.

use std::path::{Path, PathBuf};
use std::process::Command;

use nice_plug_xtask::Result;

const USAGE: &str = "usage: cargo xtask bundle <package> [--no-build] [cargo build options]\n\
                     \x20      \
                     cargo xtask au [--release | --profile P] [--target T]";

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is in the workspace")
        .to_path_buf();
    std::env::set_current_dir(&root)?;
    let mut args = std::env::args().skip(1);
    let usage = || std::io::Error::other(USAGE);
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    match args.next().as_deref() {
        Some("bundle") => {}
        Some("au") => return au(&root, &target_dir, &args.collect::<Vec<_>>()),
        _ => Err(usage())?,
    }
    let package = args.next().ok_or_else(usage)?;
    let mut rest: Vec<String> = args.collect();
    // `--no-build`: the library is already built (scripts/build.sh builds it with cargo-xwin or
    // in Docker with the app); only lay out the bundles.
    let no_build = rest.iter().any(|a| a == "--no-build");
    rest.retain(|a| a != "--no-build");
    if !no_build {
        nice_plug_xtask::build(std::slice::from_ref(&package), &rest)?;
    }
    nice_plug_xtask::bundle(&target_dir, &package, &rest, false)
}

/// The bundle name of the plugins (bundler.toml's).
const NAME: &str = "OpenRB-338";

/// Runs `cmd`; an error names it.
fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        Err(std::io::Error::other(format!("{cmd:?}: {status}")))?;
    }
    Ok(())
}

/// The value of `--name V` or `--name=V` in `args`.
fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let eq = format!("{name}=");
    args.iter().enumerate().find_map(|(i, a)| {
        if a == name {
            args.get(i + 1).map(String::as_str)
        } else {
            a.strip_prefix(&eq)
        }
    })
}

/// The proleptic Gregorian date (year, month, day) of a day count since 1970-01-01 (Howard
/// Hinnant's `civil_from_days`).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// The component's bundle version, `YYYY.M.D` of the build time in UTC (`SOURCE_DATE_EPOCH`,
/// else now): clap-wrapper makes the AU version integer `major << 16 | minor << 8 | bugfix`
/// of it, so the three parts must fit 16, 8 and 8 bits and grow with time, which the package
/// version `YYYY.MMDD.HHMM` does not (`scripts/version.sh`; `docs/plugin.md` section 15).
fn au_version() -> String {
    let secs = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64)
        });
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    format!("{y}.{m}.{d}")
}

/// `args` with `--target target` in place of theirs.
fn with_target(args: &[String], target: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--target" {
            it.next();
        } else if !a.starts_with("--target=") {
            out.push(a.clone());
        }
    }
    out.extend(["--target".to_owned(), target.to_owned()]);
    out
}

/// Builds orb-plugin with its feature `au` for the target of `args` and lays the library out
/// as the CLAP bundle `clap`.
fn build_clap(
    target_dir: &Path,
    args: &[String],
    profile_dir: &str,
    version: &str,
    clap: &Path,
) -> Result<()> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    run(Command::new(&cargo)
        .args(["build", "-p", "orb-plugin", "--features", "orb-plugin/au"])
        .args(args))?;
    let mut lib = target_dir.to_path_buf();
    if let Some(target) = option(args, "--target") {
        lib.push(target);
    }
    lib.push(profile_dir);
    lib.push("liborb_plugin.dylib");

    let _ = std::fs::remove_dir_all(clap);
    std::fs::create_dir_all(clap.join("Contents/MacOS"))?;
    std::fs::copy(&lib, clap.join("Contents/MacOS").join(NAME))?;
    let text = format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            "\n",
            r#"<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "#,
            r#""http://www.apple.com/DTDs/PropertyList-1.0.dtd">"#,
            r#"
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>{name}</string>
  <key>CFBundleIdentifier</key><string>net.emphased.openrb338.plugin.au-clap</string>
  <key>CFBundleName</key><string>{name}</string>
  <key>CFBundlePackageType</key><string>BNDL</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{version}</string>
</dict>
</plist>
"#
        ),
        name = NAME,
        version = version
    );
    std::fs::write(clap.join("Contents/Info.plist"), text)?;
    std::fs::write(clap.join("Contents/PkgInfo"), "BNDL????")?;
    run(Command::new("codesign").args(["-f", "-s", "-"]).arg(clap))
}

/// `cargo xtask au`: builds orb-plugin with its feature `au` (the CLAP entry, src/au.rs), lays
/// the library out as `OpenRB-338.clap` under `target/au/<target>/`, runs the CMake project
/// `crates/orb-plugin/au` (clap-wrapper) on it and puts the signed `OpenRB-338.component`
/// into `target/bundled/`. The CLAP is a build step only, embedded in the component.
fn au(root: &Path, target_dir: &Path, args: &[String]) -> Result<()> {
    if !cfg!(target_os = "macos") {
        Err(std::io::Error::other("the Audio Units build on macOS only"))?;
    }
    let host = if cfg!(target_arch = "aarch64") {
        "aarch64-apple-darwin"
    } else {
        "x86_64-apple-darwin"
    };
    let target = option(args, "--target").unwrap_or(host).to_owned();
    let arch = match target.as_str() {
        "aarch64-apple-darwin" => "arm64",
        "x86_64-apple-darwin" => "x86_64",
        t => Err(std::io::Error::other(format!("not a macOS target: {t}")))?,
    };
    let profile_dir = match option(args, "--profile") {
        Some("dev") => "debug",
        Some(p) => p,
        None if args.iter().any(|a| a == "--release" || a == "-r") => "release",
        None => "debug",
    };

    let work = target_dir.join("au").join(&target);
    let version = au_version();
    // the CLAP bundle the component embeds (Contents/PlugIns/OpenRB-338.clap)
    let clap = work.join(format!("{NAME}.clap"));
    build_clap(target_dir, args, profile_dir, &version, &clap)?;
    // clap-wrapper's build helper loads the CLAP to list its plugins, so the helper and that
    // CLAP must run on this machine. For the other architecture (the release's arm64 packages
    // are built on an Intel Mac) it reads a CLAP built for the host, and the CMake project is
    // built for both architectures, the component cut down to the target's below.
    let cross = target != host;
    let helper_clap = if cross {
        let clap = work.join("host").join(format!("{NAME}.clap"));
        build_clap(
            target_dir,
            &with_target(args, host),
            profile_dir,
            &version,
            &clap,
        )?;
        clap
    } else {
        clap.clone()
    };

    let build = work.join("build");
    let deployment =
        std::env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| "11.0".to_owned());
    let mut configure = Command::new("cmake");
    configure
        .arg("-S")
        .arg(root.join("crates/orb-plugin/au"))
        .arg("-B")
        .arg(&build)
        .arg("-DCMAKE_BUILD_TYPE=Release")
        .arg(format!(
            "-DCMAKE_OSX_ARCHITECTURES={}",
            if cross { "arm64;x86_64" } else { arch }
        ))
        .arg(format!("-DCMAKE_OSX_DEPLOYMENT_TARGET={deployment}"))
        .arg(format!("-DORB_CLAP={}", helper_clap.display()))
        .arg(format!("-DORB_AU_VERSION={version}"));
    // Ninja when there is one (a fresh build folder only: CMake keeps the first generator)
    if !build.join("CMakeCache.txt").exists()
        && Command::new("ninja").arg("--version").output().is_ok()
    {
        configure.args(["-G", "Ninja"]);
    }
    run(&mut configure)?;
    run(Command::new("cmake").arg("--build").arg(&build))?;

    let built = build.join(format!("{NAME}.component"));
    let out = target_dir.join("bundled").join(format!("{NAME}.component"));
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(out.parent().unwrap())?;
    // ditto keeps the bundle as it is (the embedded CLAP's signature)
    run(Command::new("ditto").arg(&built).arg(&out))?;
    // The CLAP is embedded when CMake links the component, and a new CLAP alone relinks
    // nothing ("ninja: no work to do"): the component kept the first build's plugin
    // (task-393). Embed the one just built.
    let embedded = out.join(format!("Contents/PlugIns/{NAME}.clap"));
    if !embedded.is_dir() {
        Err(std::io::Error::other(format!(
            "{}: no embedded CLAP",
            embedded.display()
        )))?;
    }
    std::fs::remove_dir_all(&embedded)?;
    run(Command::new("ditto").arg(&clap).arg(&embedded))?;
    // The Info.plist is clap-wrapper's (the five AudioComponents), which its PRE_BUILD step
    // copies into the bundle; CMake writes its own default plist there when it configures
    // again, and a build that relinks nothing does not copy clap-wrapper's back. Put it in
    // place here, whatever the build did.
    let plist = build.join("openrb338_auv2-build-helper-output/auv2_Info.plist");
    let text = std::fs::read_to_string(&plist)?;
    if !text.contains("<key>AudioComponents</key>") {
        Err(std::io::Error::other(format!(
            "{}: no AudioComponents",
            plist.display()
        )))?;
    }
    std::fs::write(out.join("Contents/Info.plist"), text)?;
    if cross {
        let bin = out.join("Contents/MacOS").join(NAME);
        run(Command::new("lipo")
            .arg(&bin)
            .args(["-thin", arch, "-output"])
            .arg(&bin))?;
    }
    // the linker's ad hoc signature of the component predates the embedded CLAP: sign the
    // whole bundle again
    run(Command::new("codesign").args(["-f", "-s", "-"]).arg(&out))?;
    run(Command::new("codesign")
        .args(["--verify", "--strict", "--deep"])
        .arg(&out))?;
    println!("Created the Audio Units at '{}'", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_au_version_is_the_utc_date() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        // 2026-12-04 08:34 UTC
        assert_eq!(civil_from_days(1_796_373_240 / 86_400), (2026, 12, 4));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
    }

    #[test]
    fn options_take_both_forms() {
        let a: Vec<String> = ["--profile", "dist", "--target=x86_64-apple-darwin"]
            .map(str::to_owned)
            .into();
        assert_eq!(option(&a, "--profile"), Some("dist"));
        assert_eq!(option(&a, "--target"), Some("x86_64-apple-darwin"));
        assert_eq!(option(&a, "--release"), None);
        let host = ["--profile", "dist", "--target", "aarch64-apple-darwin"];
        assert_eq!(with_target(&a, "aarch64-apple-darwin"), host);
        let two = host.map(str::to_owned);
        assert_eq!(with_target(&two, "aarch64-apple-darwin"), host);
    }
}
