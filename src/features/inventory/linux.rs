use super::InventoryFacts;
use std::fs::File;
use std::io::{self, Read};

const MAX_SOURCE_BYTES: u64 = 16 * 1024;

pub(crate) fn collect_inventory() -> InventoryFacts {
    let os_release = match read_source("/etc/os-release") {
        Err(error) if error.kind() == io::ErrorKind::NotFound => read_source("/usr/lib/os-release"),
        result => result,
    };
    InventoryFacts {
        distribution_id: os_release
            .ok()
            .as_deref()
            .and_then(|source| {
                source.lines().rev().find_map(|line| {
                    let value = line.strip_prefix("ID=")?.trim();
                    let value = value.trim_matches(['"', '\'']);
                    (!value.is_empty()).then(|| value.to_ascii_lowercase())
                })
            })
            .filter(|id| {
                id.bytes().all(|byte| {
                    byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
                })
            }),
        kernel_release: read_source("/proc/sys/kernel/osrelease")
            .ok()
            .map(|release| release.trim().to_owned())
            .filter(|release| {
                !release.is_empty()
                    && release
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
            }),
        memory_total_bytes: read_source("/proc/meminfo")
            .ok()
            .as_deref()
            .and_then(memory_total_bytes),
    }
}

fn read_source(path: &str) -> io::Result<String> {
    let mut source = String::new();
    File::open(path)?
        .take(MAX_SOURCE_BYTES + 1)
        .read_to_string(&mut source)?;
    if source.len() as u64 > MAX_SOURCE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "inventory source is too large",
        ));
    }
    Ok(source)
}

fn memory_total_bytes(source: &str) -> Option<u64> {
    let line = source
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?;
    let mut columns = line.split_ascii_whitespace();
    let kib = columns.next()?.parse::<u64>().ok()?;
    if kib == 0 || columns.next()? != "kB" || columns.next().is_some() {
        return None;
    }
    kib.checked_mul(1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_memory_in_bytes_and_preserves_unavailable_values() {
        assert_eq!(
            memory_total_bytes("MemTotal: 2048 kB\nMemFree: 17 kB\n"),
            Some(2_097_152)
        );
        for input in [
            "MemFree: 17 kB",
            "MemTotal: 0 kB",
            "MemTotal: 4 MB",
            "MemTotal: 4 kB extra",
            "MemTotal: 18446744073709551615 kB",
        ] {
            assert_eq!(memory_total_bytes(input), None, "{input}");
        }
    }
}
