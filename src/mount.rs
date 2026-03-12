use super::*;

use nix::mount::{MntFlags, MsFlags, mount, umount2};

// FIXME: maybe use mount tree instead
#[derive(Debug, Default)]
pub struct Mounts {
    mounts: Vec<mount::MountEntry>,
}

#[derive(Debug)]
pub struct MountEntry {
    source: Option<PathBuf>,
    target: PathBuf,
    fstype: Option<CString>,
    flags_mount: MsFlags,
    flags_unmount: MntFlags,
    data: Option<CString>,
    mounted: bool,
    unmount_on_drop: bool,
}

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
    pub fn fstype(mut self, fstype: CString) -> Self {
        self.fstype = Some(fstype);
        self
    }
    pub fn data(mut self, data: CString) -> Self {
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
    fn readonly(mut self, ro: bool) -> Self {
        if (ro) {
            self.add_mount_flags(MsFlags::MS_RDONLY)
        } else {
            self.rm_mount_flags(MsFlags::MS_RDONLY)
        }
    }
    // operations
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

impl Mounts {
    pub fn add(&mut self, entry: MountEntry) -> &mut Self {
        self.mounts.push(entry);
        self
    }
    pub fn mount_all(&mut self) -> MainResult {
        for mut i in &mut self.mounts {
            i.mount()?;
        }
        Ok(())
    }
    pub unsafe fn vec_mut(&mut self) -> &mut Vec<MountEntry> {
        &mut self.mounts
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

impl Drop for Mounts {
    fn drop(&mut self) {
        if let Err(e) = catch_unwind(AssertUnwindSafe(
            || {
                while let Some(_) = self.mounts.pop() {}
            },
        )) {
            panic!(
                "Unmount failure during recursive mount cleanup: {:?}, remaining mounts: {:?}",
                e, self.mounts
            );
        }
    }
}

// -----------------------------------------------------------------------------

pub fn base_mounts() -> Vec<MountEntry> {
    vec![
        MountEntry::new("/proc".into())
            .fstype(CString::new("proc").unwrap())
            .readonly(true),
    ]
}
