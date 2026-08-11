use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Values extracted from `/proc/meminfo`, in kibibytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemInfo {
    pub total_kb: u64,
    pub available_kb: u64,
    pub free_kb: u64,
    pub buffers_kb: u64,
    pub cached_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
}

impl MemInfo {
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    pub fn used_percent(&self) -> f64 {
        percent(self.used_kb(), self.total_kb)
    }

    pub fn available_percent(&self) -> f64 {
        percent(self.available_kb, self.total_kb)
    }

    pub fn swap_used_percent(&self) -> f64 {
        let used = self.swap_total_kb.saturating_sub(self.swap_free_kb);
        percent(used, self.swap_total_kb)
    }
}

/// Returns `part / whole` as a percentage, guarding against a zero denominator.
pub fn percent(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        (part as f64 / whole as f64) * 100.0
    }
}

/// Reads and parses a meminfo file from disk.
pub fn read_meminfo(path: &Path) -> io::Result<MemInfo> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    parse_meminfo(reader)
}

/// Parses meminfo text from any buffered reader.
pub fn parse_meminfo<R: BufRead>(reader: R) -> io::Result<MemInfo> {
    let mut values = BTreeMap::new();
    for line in reader.lines() {
        let line = line?;
        if let Some((key, value)) = parse_line(&line) {
            values.insert(key.to_string(), value);
        }
    }

    let total_kb = required(&values, "MemTotal")?;
    let available_kb = values.get("MemAvailable").copied().unwrap_or_else(|| {
        let free = values.get("MemFree").copied().unwrap_or(0);
        let buffers = values.get("Buffers").copied().unwrap_or(0);
        let cached = values.get("Cached").copied().unwrap_or(0);
        free.saturating_add(buffers).saturating_add(cached)
    });

    Ok(MemInfo {
        total_kb,
        available_kb,
        free_kb: values.get("MemFree").copied().unwrap_or(0),
        buffers_kb: values.get("Buffers").copied().unwrap_or(0),
        cached_kb: values.get("Cached").copied().unwrap_or(0),
        swap_total_kb: values.get("SwapTotal").copied().unwrap_or(0),
        swap_free_kb: values.get("SwapFree").copied().unwrap_or(0),
    })
}

fn parse_line(line: &str) -> Option<(&str, u64)> {
    let (key, rest) = line.split_once(':')?;
    let number = rest.split_whitespace().next()?;
    let value = number.parse::<u64>().ok()?;
    Some((key, value))
}

fn required(values: &BTreeMap<String, u64>, key: &str) -> io::Result<u64> {
    values.get(key).copied().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, format!("missing {key} in meminfo"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const SAMPLE: &str = "MemTotal:       1000 kB\nMemAvailable:    250 kB\nSwapTotal:      200 kB\nSwapFree:       150 kB\n";

    #[test]
    fn parses_available_memory() {
        let info = parse_meminfo(Cursor::new(SAMPLE.as_bytes())).unwrap();
        assert_eq!(info.total_kb, 1000);
        assert_eq!(info.available_kb, 250);
        assert_eq!(info.used_percent(), 75.0);
        assert_eq!(info.swap_used_percent(), 25.0);
    }

    #[test]
    fn falls_back_without_mem_available() {
        let text = "MemTotal: 1000 kB\nMemFree: 100 kB\nBuffers: 50 kB\nCached: 150 kB\n";
        let info = parse_meminfo(Cursor::new(text.as_bytes())).unwrap();
        assert_eq!(info.available_kb, 300);
    }

    #[test]
    fn reports_missing_total() {
        let error = parse_meminfo(Cursor::new("MemFree: 10 kB\n")).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
