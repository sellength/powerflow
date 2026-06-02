use std::{path::Path, process::Command};

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessEnergyItem {
    pub pid: i32,
    pub name: String,
    pub command: String,
    pub cpu_percent: f64,
    pub memory_percent: f64,
    pub energy_impact: f64,
    pub confidence: ProcessEnergyConfidence,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProcessEnergySnapshot {
    pub items: Vec<ProcessEnergyItem>,
    pub source: ProcessEnergySource,
    pub unavailable_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ProcessEnergyConfidence {
    Estimated,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ProcessEnergySource {
    ProcessListEstimate,
    Unavailable,
}

pub fn get_top_energy_consumers(limit: usize) -> ProcessEnergySnapshot {
    match read_process_list(limit) {
        Ok(items) => ProcessEnergySnapshot {
            items,
            source: ProcessEnergySource::ProcessListEstimate,
            unavailable_reason: None,
        },
        Err(err) => ProcessEnergySnapshot {
            items: Vec::new(),
            source: ProcessEnergySource::Unavailable,
            unavailable_reason: Some(err),
        },
    }
}

fn read_process_list(limit: usize) -> Result<Vec<ProcessEnergyItem>, String> {
    let output = Command::new("ps")
        .args(["-axo", "pid=,pcpu=,pmem=,comm=", "-r"])
        .output()
        .map_err(|err| format!("Unable to read process list: {err}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Process list command failed".to_string()
        } else {
            stderr
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut items = stdout
        .lines()
        .filter_map(parse_process_line)
        .filter(|item| item.energy_impact > 0.0)
        .collect::<Vec<_>>();

    items.sort_by(|a, b| {
        b.energy_impact
            .partial_cmp(&a.energy_impact)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    items.truncate(limit);

    Ok(items)
}

fn parse_process_line(line: &str) -> Option<ProcessEnergyItem> {
    let mut parts = line.split_whitespace();
    let pid = parts.next()?.parse::<i32>().ok()?;
    let cpu_percent = parts.next()?.parse::<f64>().ok()?;
    let memory_percent = parts.next()?.parse::<f64>().ok()?;
    let command = parts.collect::<Vec<_>>().join(" ");

    if command.is_empty() {
        return None;
    }

    let energy_impact = estimate_energy_impact(cpu_percent, memory_percent);

    Some(ProcessEnergyItem {
        pid,
        name: display_name(&command),
        command,
        cpu_percent,
        memory_percent,
        energy_impact,
        confidence: ProcessEnergyConfidence::Estimated,
    })
}

fn estimate_energy_impact(cpu_percent: f64, memory_percent: f64) -> f64 {
    ((cpu_percent * 1.0) + (memory_percent * 0.15)).max(0.0)
}

fn display_name(command: &str) -> String {
    Path::new(command)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(command)
        .to_string()
}
