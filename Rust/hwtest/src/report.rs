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
                    (Some((bv, unit, lower)), Some((cv, _, _))) => {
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
}
