use std::fmt::Write;
use std::fs::Metadata;

#[cfg(unix)]
#[derive(serde::Serialize)]
pub(super) struct PlatformDetails {
    pub(super) mode: u32,
    pub(super) uid: u32,
    pub(super) gid: u32,
    pub(super) inode: u64,
    pub(super) device: u64,
    pub(super) hard_links: u64,
    pub(super) block_size: u64,
    pub(super) blocks: u64,
}

#[cfg(unix)]
impl PlatformDetails {
    pub(super) fn from_metadata(metadata: &Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;

        Self {
            mode: metadata.mode(),
            uid: metadata.uid(),
            gid: metadata.gid(),
            inode: metadata.ino(),
            device: metadata.dev(),
            hard_links: metadata.nlink(),
            block_size: metadata.blksize(),
            blocks: metadata.blocks(),
        }
    }

    pub(super) fn write_human(&self, output: &mut String) {
        let _ = writeln!(output, "Owner: uid={} gid={}", self.uid, self.gid);
        let _ = writeln!(output, "Mode: 0o{:o}", self.mode & 0o7777);
        let _ = writeln!(output, "Inode: {}", self.inode);
        let _ = writeln!(output, "Device: {}", self.device);
        let _ = writeln!(output, "Hard links: {}", self.hard_links);
        let _ = writeln!(
            output,
            "Blocks: {} x {} bytes",
            self.blocks, self.block_size
        );
    }
}

#[cfg(windows)]
#[derive(serde::Serialize)]
pub(super) struct PlatformDetails {
    pub(super) file_attributes: u32,
}

#[cfg(windows)]
impl PlatformDetails {
    pub(super) fn from_metadata(metadata: &Metadata) -> Self {
        use std::os::windows::fs::MetadataExt;

        Self {
            file_attributes: metadata.file_attributes(),
        }
    }

    pub(super) fn write_human(&self, output: &mut String) {
        let _ = writeln!(output, "File attributes: 0x{:08x}", self.file_attributes);
    }
}

#[cfg(not(any(unix, windows)))]
#[derive(serde::Serialize)]
pub(super) struct PlatformDetails;

#[cfg(not(any(unix, windows)))]
impl PlatformDetails {
    pub(super) fn from_metadata(_metadata: &Metadata) -> Self {
        Self
    }

    pub(super) fn write_human(&self, _output: &mut String) {}
}
