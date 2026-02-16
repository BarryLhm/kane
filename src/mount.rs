use super::*;

use nix::mount::{MntFlags, MsFlags, mount, umount2};

#[derive(Debug)]
pub struct MountEntry {
    source: Option<PathBuf>,
    target: PathBuf,
    fstype: Option<OsString>,
    flags_mount: MsFlags,
    flags_unmount: MntFlags,
    data: Option<OsString>,
    mounted: bool,
    unmount_on_drop: bool,
}

// Builder
impl MountEntry {
    pub fn new(target: PathBuf) -> Self {
        Self {
            source: None,
            target,
            fstype: None,
            flags_mount: MsFlags::empty(),
            flags_unmount: MntFlags::MNT_DETACH,
            data: None,
            mounted: false,
            unmount_on_drop: true,
        }
    }
    pub fn new_bind(source: PathBuf, target: PathBuf) -> Self {
        Self::new(target)
            .source(source)
            .add_mount_flags(MsFlags::MS_BIND)
    }
    // fields
    pub fn source(mut self, source: PathBuf) -> Self {
        self.source = Some(source);
        self
    }
    pub fn fstype(mut self, fstype: OsString) -> Self {
        self.fstype = Some(fstype);
        self
    }
    pub fn raw_data(mut self, data: OsString) -> Self {
        self.data = Some(data);
        self
    }
    pub fn keep_mount(mut self, keep: bool) -> Self {
        self.unmount_on_drop = !keep;
        self
    }
    // flags
    fn add_mount_flags(mut self, flags: MsFlags) -> Self {
        self.flags_mount.insert(flags);
        self
    }
    fn add_unmount_flags(mut self, flags: MntFlags) -> Self {
        self.flags_unmount.insert(flags);
        self
    }
    fn rm_mount_flags(mut self, flags: MsFlags) -> Self {
        self.flags_mount.remove(flags);
        self
    }
    fn rm_unmount_flags(mut self, flags: MntFlags) -> Self {
        self.flags_unmount.remove(flags);
        self
    }
}
// Operations
impl MountEntry {
    pub fn mount(&mut self) -> MainResult {
        assert!(!self.mounted, "Cannot mount twice!\n{:?}\n", self);
        mount(
            self.source.as_deref(),
            &self.target,
            self.fstype.as_deref(),
            self.flags_mount,
            self.data.as_deref(),
        )?;
        self.mounted = true;
        Ok(())
    }
    pub fn unmount(&mut self) -> MainResult {
        assert!(
            self.mounted,
            "Cannot unmount when not mounted!\n{:?}\n",
            self
        );
        umount2(&self.target, self.flags_unmount)?;
        self.mounted = false;
        Ok(())
    }
}

impl Drop for MountEntry {
    fn drop(&mut self) {
        if !self.unmount_on_drop || !self.mounted {
            return;
        }
        expect!(self.unmount(), "Failed to cleanup mountpoint: {:?}", self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_mount_entry() {
        let mut entry = MountEntry::new("mnt".into())
            .fstype("tmpfs".into())
            .keep_mount(true);
        entry.mount();
        dbg!(entry);
    }
}
