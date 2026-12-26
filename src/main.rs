// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-apt-ftparchive — build APT `Packages`/`Release` indexes.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use apt_ftparchive::{Deb, PackagesIndex, Release};
use sha2::Digest;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("apt-ftparchive: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: apt-ftparchive <command> [options]\n\
         \n\
         commands:\n\
         \x20 packages DIR [-o OUT] [--json] [--dry-run]   build Packages index from *.deb files\n\
         \x20 release  DIR [-o OUT] [--origin O] [--label L] [--suite S] [--codename C] [--arch A] [--component K] [--json] [--dry-run]\n\
         \n\
         options:\n\
         \x20 --version, -V   print version\n\
         \x20 --help, -h      this help";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

#[derive(Clone)]
struct ReleaseOpts {
    origin: String,
    label: String,
    suite: String,
    codename: String,
    architectures: Vec<String>,
    components: Vec<String>,
    json: bool,
    dry_run: bool,
}

impl Default for ReleaseOpts {
    fn default() -> Self {
        Self {
            origin: "SigmaOS".into(),
            label: "SigmaOS".into(),
            suite: "trixie".into(),
            codename: "trixie".into(),
            architectures: vec!["amd64".into()],
            components: vec!["main".into()],
            json: false,
            dry_run: false,
        }
    }
}

fn collect_debs(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_debs(&path, out)?;
        } else if path
            .file_name()
            .map(|n| n.to_string_lossy().ends_with(".deb"))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(sha2::Sha256::digest(bytes))
}

fn json_esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn deb_to_record(path: &Path, root: &Path) -> Result<Deb, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let archive =
        sigmaos_dpkg::DebArchive::parse(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    let control = archive
        .control()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let filename = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    let get = |k: &str| control.get(k).unwrap_or("").to_string();
    Ok(Deb {
        package: control.package().map_err(|e| e.to_string())?.to_string(),
        version: control.version().map_err(|e| e.to_string())?.to_string(),
        architecture: get("Architecture"),
        maintainer: get("Maintainer"),
        section: get("Section"),
        description: get("Description"),
        installed_size: get("Installed-Size").parse().unwrap_or(0),
        filename,
        sha256: sha256_hex(&bytes),
        size: bytes.len() as u64,
    })
}

fn cmd_packages(dir: &Path, out: Option<&Path>, json: bool, dry_run: bool) -> Result<(), String> {
    let mut debs = Vec::new();
    collect_debs(dir, &mut debs).map_err(|e| format!("cannot scan {}: {e}", dir.display()))?;
    debs.sort();
    let mut index = PackagesIndex::new();
    for path in &debs {
        match deb_to_record(path, dir) {
            Ok(d) => index.add(d).map_err(|e| e.to_string())?,
            Err(e) => eprintln!("apt-ftparchive: skipping {}: {e}", path.display()),
        }
    }
    let dest = out
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dir.join("Packages"));
    if !dry_run {
        let rendered = index.render();
        std::fs::write(&dest, rendered)
            .map_err(|e| format!("cannot write {}: {e}", dest.display()))?;
    }
    if json {
        println!(
            "{{\"command\":\"packages\",\"records\":{},\"output\":\"{}\",\"dry_run\":{}}}",
            index.len(),
            json_esc(&dest.display().to_string()),
            dry_run
        );
    } else if dry_run {
        println!("dry-run: {} records -> {}", index.len(), dest.display());
    } else {
        println!("{} records -> {}", index.len(), dest.display());
    }
    Ok(())
}

fn cmd_release(dir: &Path, out: Option<&Path>, opts: &ReleaseOpts) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .map(|n| {
                    let n = n.to_string_lossy();
                    n == "Packages" || n.starts_with("Packages.") || n == "Sources"
                })
                .unwrap_or(false)
        })
        .collect();
    entries.sort();
    if entries.is_empty() {
        return Err(format!("no Packages* index files in {}", dir.display()));
    }
    let mut release = Release {
        origin: opts.origin.clone(),
        label: opts.label.clone(),
        suite: opts.suite.clone(),
        codename: opts.codename.clone(),
        date: "".into(),
        architectures: opts.architectures.clone(),
        components: opts.components.clone(),
        checksums: Default::default(),
    };
    for path in &entries {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        release.checksums.insert(
            name,
            ("SHA256".into(), sha256_hex(&bytes), bytes.len() as u64),
        );
    }
    let dest = out
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dir.join("Release"));
    if !opts.dry_run {
        std::fs::write(&dest, release.render())
            .map_err(|e| format!("cannot write {}: {e}", dest.display()))?;
    }
    if opts.json {
        println!(
            "{{\"command\":\"release\",\"checksums\":{},\"suite\":\"{}\",\"codename\":\"{}\",\"output\":\"{}\",\"dry_run\":{}}}",
            release.checksums.len(),
            json_esc(&opts.suite),
            json_esc(&opts.codename),
            json_esc(&dest.display().to_string()),
            opts.dry_run
        );
    } else if opts.dry_run {
        println!(
            "dry-run: {} checksums -> {}",
            release.checksums.len(),
            dest.display()
        );
    } else {
        println!(
            "{} checksums -> {}",
            release.checksums.len(),
            dest.display()
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("sigmaos-apt-ftparchive {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let (cmd, rest) = match args.split_first() {
        Some((c, r)) => (c.as_str(), r),
        None => usage(),
    };
    let mut dir: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut opts = ReleaseOpts::default();
    let mut custom_arches = Vec::new();
    let mut custom_comps = Vec::new();

    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "-o" => {
                i += 1;
                match rest.get(i) {
                    Some(p) => out = Some(PathBuf::from(p)),
                    None => usage(),
                }
            }
            "--origin" => {
                i += 1;
                opts.origin = rest.get(i).cloned().unwrap_or_else(|| usage());
            }
            "--label" => {
                i += 1;
                opts.label = rest.get(i).cloned().unwrap_or_else(|| usage());
            }
            "--suite" => {
                i += 1;
                opts.suite = rest.get(i).cloned().unwrap_or_else(|| usage());
            }
            "--codename" => {
                i += 1;
                opts.codename = rest.get(i).cloned().unwrap_or_else(|| usage());
            }
            "--arch" => {
                i += 1;
                custom_arches.push(rest.get(i).cloned().unwrap_or_else(|| usage()));
            }
            "--component" => {
                i += 1;
                custom_comps.push(rest.get(i).cloned().unwrap_or_else(|| usage()));
            }
            "--json" => opts.json = true,
            "--dry-run" => opts.dry_run = true,
            a if a.starts_with('-') => {
                eprintln!("apt-ftparchive: unknown option: {a}");
                usage();
            }
            a => {
                if dir.is_some() {
                    usage();
                }
                dir = Some(PathBuf::from(a));
            }
        }
        i += 1;
    }
    if !custom_arches.is_empty() {
        opts.architectures = custom_arches;
    }
    if !custom_comps.is_empty() {
        opts.components = custom_comps;
    }
    let dir = match dir {
        Some(d) => d,
        None => usage(),
    };
    let result = match cmd {
        "packages" => cmd_packages(&dir, out.as_deref(), opts.json, opts.dry_run),
        "release" => cmd_release(&dir, out.as_deref(), &opts),
        _ => usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}
