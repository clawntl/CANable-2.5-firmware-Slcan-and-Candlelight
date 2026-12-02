// SPDX-License-Identifier: AGPL-3.0-or-later
//! Test results: printed while the tests run, saved as Markdown and JSON, compared between runs.

use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Pass,
    Fail,
    Warn,
    Skip,
    Info,
}

impl Status {
    fn mark(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::Warn => "WARN",
            Status::Skip => "SKIP",
            Status::Info => "INFO",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Check {
    pub name: String,
    pub status: Status,
    pub detail: String,
    /// a measured value, compared between runs (higher is better unless `lower_better`)
    pub metric: Option<(f64, &'static str, bool)>,
}

/// One run: one firmware file (or the firmware already on the adapter) and one firmware type.
#[derive(Clone, Debug)]
pub struct Run {
    pub label: String,
    pub firmware: String,
    pub checks: Vec<Check>,
    /// "Candlelight" / "Slcan" for test runs that are compared
    pub kind: String,
    /// the reference run of its kind (the release firmware)
    pub baseline: bool,
}

impl Run {
    pub fn new(label: &str, firmware: &str) -> Self {
        println!("\n=== {label}: {firmware} ===");
        Run { label: label.into(), firmware: firmware.into(), checks: Vec::new(), kind: String::new(), baseline: false }
    }

    pub fn add(&mut self, name: &str, status: Status, detail: impl Into<String>) {
        let detail = detail.into();
        println!("  [{}] {name}{}", status.mark(), if detail.is_empty() { String::new() } else { format!(": {detail}") });
        self.checks.push(Check { name: name.into(), status, detail, metric: None });
    }

    pub fn metric(&mut self, name: &str, status: Status, value: f64, unit: &'static str, lower_better: bool, detail: impl Into<String>) {
        let detail = detail.into();
        println!("  [{}] {name}: {value:.1} {unit}{}", status.mark(), if detail.is_empty() { String::new() } else { format!(" ({detail})") });
        self.checks.push(Check { name: name.into(), status, detail, metric: Some((value, unit, lower_better)) });
    }

    /// Records Ok as a pass, Err as a failure.
    pub fn result<T>(&mut self, name: &str, r: &Result<T, String>, ok_detail: impl Into<String>) -> bool {
        match r {
            Ok(_) => {
                self.add(name, Status::Pass, ok_detail);
                true
            }
            Err(e) => {
                self.add(name, Status::Fail, e.clone());
                false
            }
        }
    }

    /// Firmware profiling readings ("P1 loop=8000 max=40us irq=12.3%/4000 ..."), one row per value.
    pub fn profile(&mut self, test: &str, lines: &[String]) {
        for line in lines {
            for tok in line.split_whitespace().skip(1) {
                let Some((key, val)) = tok.split_once('=') else { continue };
                let name = |what: &str| format!("{test} – fw {what}");
                // "12.3%/4567": share of the time and calls per second
                if let Some((pct, rate)) = val.split_once("%/") {
                    if let (Ok(p), Ok(r)) = (pct.parse::<f64>(), rate.parse::<f64>()) {
                        self.metric(&name(&format!("{key} time")), Status::Info, p, "%", true, "");
                        self.metric(&name(&format!("{key} calls")), Status::Info, r, "/s", true, "");
                    }
                } else if let Some(p) = val.strip_suffix('%') {
                    if let Ok(p) = p.parse::<f64>() {
                        self.metric(&name(&format!("{key} time")), Status::Info, p, "%", true, "");
                    }
                } else if let Some(us) = val.strip_suffix("us") {
                    if let Ok(v) = us.parse::<f64>() {
                        self.metric(&name(&format!("{key} pass")), Status::Info, v, "µs", true, "");
                    }
                } else if let Ok(v) = val.parse::<f64>() {
                    self.metric(&name(key), Status::Info, v, "/s", false, "");
                }
            }
        }
    }

    pub fn failures(&self) -> usize {
        self.checks.iter().filter(|c| c.status == Status::Fail).count()
    }

    fn get(&self, name: &str) -> Option<&Check> {
        self.checks.iter().find(|c| c.name == name)
    }
}

/// Which of the firmware's profiling lines ("P1 …" to "P3 …", see Firmware/profile.c) a debug message is.
pub fn profile_slot(text: &str) -> Option<usize> {
    ["P1 ", "P2 ", "P3 "].iter().position(|p| text.starts_with(p))
}

pub struct Report {
    pub runs: Vec<Run>,
    pub notes: Vec<String>,
}

impl Report {
    pub fn new() -> Self {
        Report { runs: Vec::new(), notes: Vec::new() }
    }

    pub fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        println!("{s}");
        self.notes.push(s);
    }

    pub fn total_failures(&self) -> usize {
        self.runs.iter().map(Run::failures).sum()
    }

    /// Pairs of runs to compare: the same test on the baseline and the candidate firmware.
    fn pairs(&self) -> Vec<(&Run, &Run)> {
        let mut v = Vec::new();
        for b in self.runs.iter().filter(|r| r.baseline && !r.kind.is_empty()) {
            for c in self.runs.iter().filter(|r| !r.baseline && r.kind == b.kind) {
                v.push((b, c));
            }
        }
        v
    }

    pub fn markdown(&self, title: &str) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "# {title}\n");
        for n in &self.notes {
            let _ = writeln!(s, "- {n}");
        }
        let fails = self.total_failures();
        let _ = writeln!(s, "\n**Result: {}**\n", if fails == 0 { "all checks passed".to_string() } else { format!("{fails} check(s) failed") });

        for (b, c) in self.pairs() {
            let _ = writeln!(s, "## Comparison: {} → {}\n", b.label, c.label);
            let _ = writeln!(s, "Baseline: `{}`  \nCandidate: `{}`\n", b.firmware, c.firmware);
            let _ = writeln!(s, "| Check | Baseline | Candidate | |\n|---|---|---|---|");
            for cc in &c.checks {
                let bc = b.get(&cc.name);
                let (bv, cv, flag) = match (bc.and_then(|x| x.metric), cc.metric) {
                    // only tested on the candidate (replug, sleep): nothing to compare
                    _ if bc.is_none() => ("–".to_string(), cc.status.mark().to_string(), String::new()),
                    (Some((bv, unit, _)), Some((cv, _, _))) if cc.name.contains(" – fw ") => {
                        let change = if bv.abs() > 1e-9 { format!("{:+.0} %", (cv - bv) / bv * 100.0) } else { String::new() };
                        (format!("{bv:.1} {unit}"), format!("{cv:.1} {unit}"), change)
                    }
                    // a failed test's speed means nothing: show FAIL instead
                    (Some((bv, unit, lower)), Some((cv, _, _))) if cc.status != Status::Fail && bc.is_some_and(|x| x.status != Status::Fail) => {
                        let change = if bv.abs() > 1e-9 { (cv - bv) / bv * 100.0 } else { 0.0 };
                        // times (ms) vary from run to run: flag only clear differences
                        let worse = if unit == "ms" {
                            change > 25.0 && cv - bv > 150.0
                        } else if lower {
                            change > 10.0
                        } else {
                            change < -10.0
                        };
                        (format!("{bv:.1} {unit}"), format!("{cv:.1} {unit}"), if worse { format!("⚠ {change:+.0} %") } else { format!("{change:+.0} %") })
                    }
                    _ => {
                        let bs = bc.map(|x| x.status.mark()).unwrap_or("–");
                        let differs = bc.map(|x| x.status != cc.status || (x.status == Status::Info && x.detail != cc.detail)).unwrap_or(true);
                        (bs.to_string(), cc.status.mark().to_string(), if differs { "⚠ differs".into() } else { String::new() })
                    }
                };
                let _ = writeln!(s, "| {} | {} | {} | {} |", cc.name, bv, cv, flag);
            }
            let _ = writeln!(s);
        }

        for r in &self.runs {
            let _ = writeln!(s, "## {} — `{}`\n", r.label, r.firmware);
            let _ = writeln!(s, "| | Check | Details |\n|---|---|---|");
            for c in &r.checks {
                let d = match c.metric {
                    Some((v, unit, _)) if c.detail.is_empty() => format!("{v:.1} {unit}"),
                    Some((v, unit, _)) => format!("{v:.1} {unit} — {}", c.detail),
                    None => c.detail.clone(),
                };
                let _ = writeln!(s, "| {} | {} | {} |", c.status.mark(), c.name, d.replace('|', "/").replace('\n', " "));
            }
            let _ = writeln!(s);
        }
        s
    }

    pub fn json(&self) -> Value {
        json!({
            "notes": self.notes,
            "runs": self.runs.iter().map(|r| json!({
                "label": r.label,
                "firmware": r.firmware,
                "checks": r.checks.iter().map(|c| json!({
                    "name": c.name,
                    "status": c.status.mark(),
                    "detail": c.detail,
                    "value": c.metric.map(|m| m.0),
                    "unit": c.metric.map(|m| m.1),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })
    }

    pub fn save(&self, dir: &Path, title: &str) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
        std::fs::write(dir.join("report.md"), self.markdown(title)).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("results.json"), serde_json::to_string_pretty(&self.json()).unwrap_or_default()).map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Several runs of the same comparison in one table: speeds of every run and their average, then every failed check.
pub fn summary(reports: &[Report]) -> String {
    let mut s = String::from("# CANable hardware test: summary\n\n");
    for n in reports.first().map(|r| r.notes.as_slice()).unwrap_or(&[]).iter().filter(|n| !n.starts_with("Tested first")) {
        let _ = writeln!(s, "- {n}");
    }
    let fails: usize = reports.iter().map(Report::total_failures).sum();
    let _ = writeln!(s, "- Runs: {}\n\n**Result: {}**\n", reports.len(), if fails == 0 { "all checks passed".to_string() } else { format!("{fails} check(s) failed") });

    // speeds: one row per firmware type and test, in the order they were measured
    let mut rows: Vec<(String, String)> = Vec::new();
    for c in reports.iter().flat_map(|r| &r.runs).flat_map(|run| run.checks.iter().map(move |c| (run, c))) {
        let row = (c.0.kind.clone(), c.1.name.clone());
        if matches!(c.1.metric, Some((_, "frames/s", _))) && !row.0.is_empty() && !rows.contains(&row) {
            rows.push(row);
        }
    }
    // one value per run; None: the test failed, so its speed means nothing
    let values = |kind: &str, name: &str, base: bool| -> Vec<Option<f64>> {
        let of = reports.iter().flat_map(|r| &r.runs).filter(|r| r.baseline == base && r.kind == kind);
        of.filter_map(|r| r.get(name)).map(|c| c.metric.filter(|_| c.status != Status::Fail).map(|m| m.0)).collect()
    };
    let average = |v: &[Option<f64>]| {
        let ok: Vec<f64> = v.iter().flatten().copied().collect();
        (!ok.is_empty()).then(|| ok.iter().sum::<f64>() / ok.len() as f64)
    };
    let cell = |v: &[Option<f64>]| {
        let each: Vec<String> = v.iter().map(|x| x.map_or("failed".into(), |x| format!("{x:.0}"))).collect();
        let avg = average(v).map_or("–".into(), |a| format!("{a:.0}"));
        if v.is_empty() { "not measured".into() } else { format!("**{avg}** ({})", each.join(", ")) }
    };
    let _ = writeln!(s, "## Speed\n\nFrames/s: average (each run). A failed test, for example one that lost frames, is not counted: see the failed checks.\n");
    let _ = writeln!(s, "| Firmware | Test | Baseline | Candidate | Difference |\n|---|---|---|---|---|");
    for (kind, name) in &rows {
        let (b, c) = (values(kind, name, true), values(kind, name, false));
        let diff = match (average(&b), average(&c)) {
            (Some(b), Some(c)) => format!("{:+.1} %", (c / b - 1.0) * 100.0),
            _ => "–".to_string(),
        };
        let _ = writeln!(s, "| {kind} | {name} | {} | {} | {diff} |", cell(&b), cell(&c));
    }

    let _ = writeln!(s, "\n## Failed checks\n");
    if fails == 0 {
        let _ = writeln!(s, "None.");
    } else {
        let _ = writeln!(s, "| Run | Firmware | Check | Details |\n|---|---|---|---|");
    }
    for (i, r) in reports.iter().enumerate() {
        for run in &r.runs {
            for c in run.checks.iter().filter(|c| c.status == Status::Fail) {
                let _ = writeln!(s, "| {} | {} | {} | {} |", i + 1, run.label, c.name, c.detail.replace('|', "/").replace('\n', " "));
            }
        }
    }
    s
}

/// Packs a folder (with its subfolders) into a zip file.
pub fn zip_folder(dir: &Path, zip_file: &Path) -> Result<(), String> {
    fn add(z: &mut zip::ZipWriter<std::fs::File>, dir: &Path, prefix: &str) -> Result<(), String> {
        let mut entries: Vec<_> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = format!("{prefix}{}", e.file_name().to_string_lossy());
            if e.path().is_dir() {
                add(z, &e.path(), &format!("{name}/"))?;
            } else {
                z.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
                let mut f = std::fs::File::open(e.path()).map_err(|e| e.to_string())?;
                std::io::copy(&mut f, z).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
    let f = std::fs::File::create(zip_file).map_err(|e| format!("Cannot create {}: {e}", zip_file.display()))?;
    let mut z = zip::ZipWriter::new(f);
    add(&mut z, dir, "")?;
    z.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparison_table() {
        let mut r = Report::new();
        let mut b = Run::new("baseline Candlelight", "old.dfu");
        b.kind = "Candlelight".into();
        b.baseline = true;
        b.add("Identify", Status::Pass, "");
        b.metric("Throughput", Status::Pass, 8000.0, "frames/s", false, "");
        b.add("USB: Product", Status::Info, "Candlelight 2.5 - X");
        b.metric("Enter DFU mode", Status::Pass, 797.0, "ms", true, "");
        let mut c = Run::new("candidate Candlelight", "new.dfu");
        c.kind = "Candlelight".into();
        c.add("Identify", Status::Fail, "timeout");
        c.metric("Enter DFU mode", Status::Pass, 895.0, "ms", true, "");
        c.metric("Throughput", Status::Pass, 6000.0, "frames/s", false, "");
        c.add("USB: Product", Status::Info, "Candlelight 2.5 - Y");
        c.add("Replug 1: found again", Status::Pass, "");
        r.runs.push(b);
        r.runs.push(c);
        let md = r.markdown("t");
        assert!(md.contains("1 check(s) failed"));
        assert!(md.contains("| Identify | PASS | FAIL | ⚠ differs |"));
        assert!(md.contains("⚠ -25 %"));
        assert!(md.contains("| USB: Product | INFO | INFO | ⚠ differs |"));
        assert!(md.contains("| Replug 1: found again | – | PASS |  |"), "{md}");
        assert!(md.contains("| Enter DFU mode | 797.0 ms | 895.0 ms | +12 % |"), "{md}");

        let mut p = Run::new("x", "y");
        p.profile("T", &["P1 loop=81234 max=55us irq=12.3%/4567 task=0.0%/0".into(), "P2 buf=20.5% can=30.1% out=6800 in=900 ib=12 cf=0".into()]);
        let get = |n: &str| p.checks.iter().find(|c| c.name == n).and_then(|c| c.metric).map(|m| m.0);
        assert_eq!(get("T – fw loop"), Some(81234.0));
        assert_eq!(get("T – fw max pass"), Some(55.0));
        assert_eq!(get("T – fw irq time"), Some(12.3));
        assert_eq!(get("T – fw irq calls"), Some(4567.0));
        assert_eq!(get("T – fw buf time"), Some(20.5));
        assert_eq!(get("T – fw ib"), Some(12.0));
    }

    #[test]
    fn summary_of_runs() {
        let report = |base: f64, cand: Option<f64>| {
            let mut r = Report::new();
            for (label, v, baseline) in [("baseline Slcan", Some(base), true), ("candidate Slcan", cand, false)] {
                let mut run = Run::new(label, "x.dfu");
                run.kind = "Slcan".into();
                run.baseline = baseline;
                match v {
                    Some(v) => run.metric("Throughput", Status::Pass, v, "frames/s", false, ""),
                    None => run.add("Throughput", Status::Fail, "no answer"),
                }
                run.metric("Enter DFU mode", Status::Pass, 700.0, "ms", true, "");
                r.runs.push(run);
            }
            r
        };
        let md = summary(&[report(1000.0, Some(900.0)), report(2000.0, None)]);
        assert!(md.contains("| Slcan | Throughput | **1500** (1000, 2000) | **900** (900, failed) | -40.0 % |"), "{md}");
        assert!(md.contains("| 2 | candidate Slcan | Throughput | no answer |"), "{md}");
        assert!(md.contains("1 check(s) failed") && !md.contains("Enter DFU"), "{md}");
        // a test that failed half-way has a value, but it is not a speed
        let mut broken = report(1000.0, Some(5000.0));
        broken.runs[1].checks[0].status = Status::Fail;
        let md = summary(&[broken]);
        assert!(md.contains("| Slcan | Throughput | **1000** (1000) | **–** (failed) | – |"), "{md}");
        let mut broken = report(1000.0, Some(5000.0));
        broken.runs[1].checks[0].status = Status::Fail;
        let md = broken.markdown("t");
        assert!(md.contains("| Throughput | PASS | FAIL | ⚠ differs |"), "{md}");
        assert!(summary(&[report(1.0, Some(1.0))]).contains("None."));
    }

    #[test]
    fn zip_of_a_folder() {
        let dir = std::env::temp_dir().join(format!("hwtest-zip-{}", std::process::id()));
        let zip_file = dir.with_extension("zip");
        std::fs::create_dir_all(dir.join("run1")).unwrap();
        std::fs::write(dir.join("summary.md"), "s").unwrap();
        std::fs::write(dir.join("run1/report.md"), "r").unwrap();
        zip_folder(&dir, &zip_file).unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(&zip_file).unwrap()).unwrap();
        assert_eq!(z.len(), 2);
        assert_eq!(std::io::read_to_string(z.by_name("run1/report.md").unwrap()).unwrap(), "r");
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_file(&zip_file).unwrap();
    }
}
