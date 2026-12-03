use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct DiskUsage {
    pub filesystem: String,
    pub total_kb: u64,
    pub used_kb: u64,
    pub used_percent: u8,
    pub mount: String,
}

static VIRTUAL_FS_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn parse_disk_usage(output: &str) -> Vec<DiskUsage> {
    let mut disks = Vec::new();
    let lines: Vec<&str> = output.lines().collect();
    if lines.len() <= 1 {
        return disks;
    }

    for line in &lines[1..] {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 {
            continue;
        }

        let total_kb = match fields[1].parse::<u64>() {
            Ok(v) if v > 0 => v,
            _ => continue,
        };

        let used_kb = match fields[2].parse::<u64>() {
            Ok(v) => v,
            _ => continue,
        };

        let percent_str = fields[4].trim_end_matches('%');
        let used_percent = match percent_str.parse::<u8>() {
            Ok(v) if v <= 100 => v,
            _ => continue,
        };

        let mount = fields[5..].join(" ");
        if mount.is_empty() {
            continue;
        }

        disks.push(DiskUsage {
            filesystem: fields[0].to_string(),
            total_kb,
            used_kb,
            used_percent,
            mount,
        });
    }

    disks
}

pub fn is_persistent_disk(disk: &DiskUsage) -> bool {
    let re = VIRTUAL_FS_REGEX.get_or_init(|| {
        Regex::new(r"(?i)^(tmpfs|devtmpfs|udev|overlay|squashfs|proc|sysfs|cgroup2?|devpts|mqueue|securityfs|debugfs|tracefs|pstore|configfs|fusectl|hugetlbfs|rpc_pipefs|autofs)(\b|$)").unwrap()
    });

    !re.is_match(&disk.filesystem)
        && !disk.mount.contains("/overlay")
        && !disk.mount.contains("/snap")
        && !disk.mount.contains("/docker")
        && !disk.mount.starts_with("/var/lib/")
}

fn format_size(size_kb: u64) -> String {
    if size_kb >= 1024 * 1024 {
        format!("{:.1}G", size_kb as f64 / (1024.0 * 1024.0))
    } else if size_kb >= 1024 {
        format!("{}M", size_kb / 1024)
    } else {
        format!("{}K", size_kb)
    }
}

pub fn format_root_disk_usage(output: &str) -> String {
    let disks = parse_disk_usage(output);
    match disks.into_iter().find(|d| d.mount == "/") {
        Some(root) => format!(
            "{}/{} ({}%)",
            format_size(root.used_kb),
            format_size(root.total_kb),
            root.used_percent
        ),
        None => "data tidak tersedia".to_string(),
    }
}
