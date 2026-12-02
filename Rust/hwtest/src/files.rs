// SPDX-License-Identifier: AGPL-3.0-or-later
//! Firmware file sets: the latest GitHub release, a folder of .dfu files, or a CI artifact zip.

use canable25::{dfufile, fwmatch};
use std::io::Read;
use std::path::Path;

pub const REPO: &str = "clawntl/CANable-2.5-firmware-Slcan-and-Candlelight";

pub struct FwFile {
    pub name: String,
    pub kind: String,
    pub board: String,
    pub mcu: String,
    pub bytes: Vec<u8>,
}

pub struct FwSet {
    pub source: String,
    pub files: Vec<FwFile>,
}

/// "Candlelight2.5 - WeActStudioV2 - STM32G431.dfu" → (kind, board, mcu).
/// GitHub release assets have the spaces replaced by dots: "Candlelight2.5.-.WeActStudioV2.-.STM32G431.dfu".
pub fn parse_name(name: &str) -> Option<(String, String, String)> {
    let stem = name.strip_suffix(".dfu")?.replace(".-.", " - ");
    let p: Vec<&str> = stem.split(" - ").map(str::trim).collect();
    if p.len() != 3 {
        return None;
    }
    let kind = if p[0].starts_with("Candlelight") {
        "Candlelight"
    } else if p[0].starts_with("Slcan") {
        "Slcan"
    } else {
        return None;
    };
    Some((kind.into(), p[1].into(), p[2].into()))
}

impl FwSet {
    /// `spec`: "release" (latest GitHub release), a folder, or a .zip (e.g. a GitHub Actions artifact).
    pub fn load(spec: &str) -> Result<FwSet, String> {
        let mut raw: Vec<(String, Vec<u8>)> = Vec::new();
        let source;
        if spec == "release" || spec.starts_with("tag:") {
            let url = match spec.strip_prefix("tag:") {
                Some(t) => format!("https://api.github.com/repos/{REPO}/releases/tags/{t}"),
                None => format!("https://api.github.com/repos/{REPO}/releases/latest"),
            };
            let rel: serde_json::Value = get_json(&url)?;
            let tag = rel["tag_name"].as_str().unwrap_or("?").to_string();
            source = if rel["prerelease"].as_bool().unwrap_or(false) {
                format!("test build {}", rel["name"].as_str().unwrap_or(&tag).trim_start_matches("Test build: "))
            } else {
                format!("release {tag}")
            };
            println!("Downloading the firmware of {source} …");
            for a in rel["assets"].as_array().cloned().unwrap_or_default() {
                let name = a["name"].as_str().unwrap_or("").to_string();
                if name.ends_with(".dfu") {
                    let url = a["browser_download_url"].as_str().unwrap_or("");
                    raw.push((name, get_bytes(url)?));
                }
            }
        } else {
            let p = Path::new(spec);
            source = spec.to_string();
            if p.is_dir() {
                for e in std::fs::read_dir(p).map_err(|e| format!("Cannot read {spec}: {e}"))?.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.ends_with(".dfu") {
                        raw.push((name, std::fs::read(e.path()).map_err(|e| e.to_string())?));
                    }
                }
            } else if spec.ends_with(".zip") {
                let f = std::fs::File::open(p).map_err(|e| format!("Cannot open {spec}: {e}"))?;
                let mut z = zip::ZipArchive::new(f).map_err(|e| format!("{spec} is not a zip file: {e}"))?;
                for i in 0..z.len() {
                    let mut e = z.by_index(i).map_err(|e| e.to_string())?;
                    let name = e.name().rsplit('/').next().unwrap_or("").to_string();
                    if name.ends_with(".dfu") {
                        let mut b = Vec::new();
                        e.read_to_end(&mut b).map_err(|e| e.to_string())?;
                        raw.push((name, b));
                    }
                }
            } else if spec.ends_with(".dfu") {
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                raw.push((name, std::fs::read(p).map_err(|e| format!("Cannot read {spec}: {e}"))?));
            } else {
                return Err(format!("'{spec}' is not a folder, .zip or .dfu file (or 'release')"));
            }
        }
        let files: Vec<FwFile> = raw
            .into_iter()
            .filter_map(|(name, bytes)| parse_name(&name).map(|(kind, board, mcu)| FwFile { name, kind, board, mcu, bytes }))
            .collect();
        if files.is_empty() {
            return Err(format!("No firmware files (\"Candlelight2.5 - Board - MCU.dfu\") in {source}"));
        }
        Ok(FwSet { source, files })
    }

    /// The file of the given type for the adapter's board and processor.
    pub fn pick(&self, kind: &str, d: &fwmatch::Detected) -> Option<&FwFile> {
        let want = fwmatch::Detected { kind: kind.into(), board: d.board.clone(), mcu: d.mcu.clone() };
        self.files.iter().find(|f| f.kind == kind && fwmatch::matches(&want, &f.kind, &f.board, &f.mcu))
    }
}

/// A branch build published by CI as a pre-release "test-<branch>".
pub struct TestBuild {
    pub tag: String,
    pub branch: String,
    /// (file name, download URL)
    pub assets: Vec<(String, String)>,
}

/// The test builds of a repository ("owner/name"), newest first.
pub fn test_builds(repo: &str) -> Result<Vec<TestBuild>, String> {
    let list = get_json(&format!("https://api.github.com/repos/{repo}/releases?per_page=100"))?;
    let mut out = Vec::new();
    for r in list.as_array().cloned().unwrap_or_default() {
        let tag = r["tag_name"].as_str().unwrap_or("").to_string();
        if !r["prerelease"].as_bool().unwrap_or(false) || !tag.starts_with("test-") {
            continue;
        }
        let branch = r["name"].as_str().unwrap_or(&tag).trim_start_matches("Test build: ").to_string();
        let assets = r["assets"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|a| Some((a["name"].as_str()?.to_string(), a["browser_download_url"].as_str()?.to_string())))
            .collect();
        out.push(TestBuild { tag, branch, assets });
    }
    Ok(out)
}

/// Downloads a CAN Bench test build for this computer and unpacks it into `dir`.
/// Returns the path of the program.
pub fn fetch_can_bench(b: &TestBuild, dir: &Path) -> Result<std::path::PathBuf, String> {
    let suffix = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", _) => "-linux-x64.tar.gz",
        ("windows", _) => "-windows-x64.zip",
        ("macos", "aarch64") => "-macos-arm64.zip",
        ("macos", _) => "-macos-x64.zip",
        (os, _) => return Err(format!("no CAN Bench build for {os}")),
    };
    let (name, url) = b.assets.iter().find(|(n, _)| n.ends_with(suffix)).ok_or_else(|| format!("{} has no {suffix}", b.tag))?;
    println!("Downloading CAN Bench {} ({name}) …", b.branch);
    let bytes = get_bytes(url)?;
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if name.ends_with(".tar.gz") {
        tar::Archive::new(flate2::read::GzDecoder::new(&bytes[..])).unpack(dir).map_err(|e| format!("{name}: {e}"))?;
    } else {
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).and_then(|mut z| z.extract(dir)).map_err(|e| format!("{name}: {e}"))?;
    }
    let exe = if cfg!(windows) { "can-bench.exe" } else { "can-bench" };
    let found = find_file(dir, exe).ok_or_else(|| format!("{exe} not found in {name}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&found, std::fs::Permissions::from_mode(0o755));
    }
    Ok(found)
}

fn find_file(dir: &Path, name: &str) -> Option<std::path::PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_file(&p, name) {
                return Some(f);
            }
        } else if e.file_name() == name {
            return Some(p);
        }
    }
    None
}

impl FwFile {
    pub fn parse(&self) -> Result<dfufile::DfuFile, String> {
        dfufile::parse(&self.bytes).map_err(|e| format!("{}: {e}", self.name))
    }
}

fn agent() -> ureq::Agent {
    // the operating system's certificates (works behind company proxies too)
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder().user_agent("canable-hwtest").tls_config(tls).build().into()
}

fn get_json(url: &str) -> Result<serde_json::Value, String> {
    let body = agent()
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub request failed: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    agent()
        .get(url)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?
        .body_mut()
        .with_config()
        .limit(16 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(
            parse_name("Candlelight2.5 - WeActStudioV2 - STM32G431.dfu"),
            Some(("Candlelight".into(), "WeActStudioV2".into(), "STM32G431".into()))
        );
        assert_eq!(parse_name("Slcan2.5 - Multiboard - STM32G473.dfu").unwrap().0, "Slcan");
        assert_eq!(parse_name("Candlelight2.5.-.WeActStudioV2.-.STM32G431.dfu").unwrap().1, "WeActStudioV2");
        assert!(parse_name("SHA256SUMS.txt").is_none());
    }

    #[test]
    #[ignore] // network: cargo test -- --ignored
    fn latest_release_has_a_file_for_every_board() {
        let set = FwSet::load("release").unwrap();
        for (board, mcu) in [("WeAct Studio v2", "STM32G431"), ("WeAct Studio v1", "STM32G0B1"), ("Multiboard", "STM32G473xx"), ("MKS Makerbase V2.5", "STM32G431")] {
            let d = fwmatch::Detected { kind: String::new(), board: board.into(), mcu: mcu.into() };
            for kind in ["Candlelight", "Slcan"] {
                let f = set.pick(kind, &d).unwrap_or_else(|| panic!("{kind} {board}"));
                assert!(f.parse().is_ok(), "{}", f.name);
            }
        }
    }
}
