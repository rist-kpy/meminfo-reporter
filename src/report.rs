use crate::meminfo::MemInfo;

/// Pressure bands used by the CLI exit codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureLevel {
    Ok,
    Warning,
    Critical,
}

/// Percentage thresholds for used memory.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub warn_percent: f64,
    pub critical_percent: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            warn_percent: 90.0,
            critical_percent: 97.0,
        }
    }
}

/// Snapshot of the values printed by the command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    pub level: PressureLevel,
    pub used_percent: f64,
    pub available_percent: f64,
    pub swap_used_percent: f64,
}

/// Classifies used memory against the configured thresholds.
pub fn classify(used_percent: f64, thresholds: Thresholds) -> PressureLevel {
    if used_percent >= thresholds.critical_percent {
        PressureLevel::Critical
    } else if used_percent >= thresholds.warn_percent {
        PressureLevel::Warning
    } else {
        PressureLevel::Ok
    }
}

/// Builds a report from a parsed meminfo snapshot.
pub fn build_report(mem: &MemInfo, thresholds: Thresholds) -> Report {
    let used_percent = mem.used_percent();
    Report {
        level: classify(used_percent, thresholds),
        used_percent,
        available_percent: mem.available_percent(),
        swap_used_percent: mem.swap_used_percent(),
    }
}

/// Formats the report as one line with stable keys.
pub fn format_report(report: &Report) -> String {
    let status = match report.level {
        PressureLevel::Ok => "ok",
        PressureLevel::Warning => "warning",
        PressureLevel::Critical => "critical",
    };
    format!(
        "status={status} used={:.1}% available={:.1}% swap={:.1}%",
        report.used_percent, report.available_percent, report.swap_used_percent
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_bands() {
        let thresholds = Thresholds::default();
        assert_eq!(classify(10.0, thresholds), PressureLevel::Ok);
        assert_eq!(classify(90.0, thresholds), PressureLevel::Warning);
        assert_eq!(classify(97.0, thresholds), PressureLevel::Critical);
    }

    #[test]
    fn formats_stable_keys() {
        let report = Report {
            level: PressureLevel::Warning,
            used_percent: 91.24,
            available_percent: 8.76,
            swap_used_percent: 0.0,
        };
        assert_eq!(
            format_report(&report),
            "status=warning used=91.2% available=8.8% swap=0.0%"
        );
    }
}
