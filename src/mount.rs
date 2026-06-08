use crate::*;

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
    mount_flags: MountFlags,
    unmount_flags: UnmountFlags,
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
            mount_flags: MountFlags::empty(),
            unmount_flags: UnmountFlags::MNT_DETACH,
            data: None,
            mounted: false,
            unmount_on_drop: true,
        }
    }
    pub fn new_bind(source: PathBuf, target: PathBuf) -> Self {
        Self::new(target)
            .source(source)
            .add_mount_flags(MountFlags::MS_BIND)
    }
    pub fn new_mask(target: PathBuf) -> Self {
        Self::new(target)
            .source("tmpfs".into())
            .add_mount_flags(MountFlags::MS_RDONLY)
            .data(c"size=0k".into())
    }
    /// # Safety
    /// use only when /dev/null is accessible e.g. created in container or before changing root.
    pub unsafe fn new_mask_file(target: PathBuf) -> Self {
        Self::new(target)
            .source("/dev/null".into())
            .add_mount_flags(MountFlags::MS_RDONLY | MountFlags::MS_BIND)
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
    pub fn add_mount_flags(mut self, flags: MountFlags) -> Self {
        self.mount_flags.insert(flags);
        self
    }
    pub fn add_unmount_flags(mut self, flags: UnmountFlags) -> Self {
        self.unmount_flags.insert(flags);
        self
    }
    pub fn rm_mount_flags(mut self, flags: MountFlags) -> Self {
        self.mount_flags.remove(flags);
        self
    }
    pub fn rm_unmount_flags(mut self, flags: UnmountFlags) -> Self {
        self.unmount_flags.remove(flags);
        self
    }
    pub fn readonly(mut self, ro: bool) -> Self {
        self.mount_flags.set(MountFlags::MS_RDONLY, ro);
        self
    }
    // operations
    pub fn mount(&mut self) -> MainResult {
        assert!(!self.mounted, "Cannot mount twice!\n{:?}\n", self);
        mount(
            self.source.as_deref(),
            &self.target,
            self.fstype.as_deref(),
            self.mount_flags,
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
        unmount(&self.target, self.unmount_flags)?;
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
    /// # Safety
    /// it's safe if you know what you're doing.
    pub unsafe fn vec_mut(&mut self) -> &mut Vec<MountEntry> {
        &mut self.mounts
    }
}

impl Drop for MountEntry {
    fn drop(&mut self) {
        if !self.unmount_on_drop || !self.mounted {
            return;
        }
        expect!(self.unmount(), "Failed to cleanup mountpoint: {:#?}", self);
    }
}

impl Drop for Mounts {
    fn drop(&mut self) {
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| while self.mounts.pop().is_some() {})) {
            panic!(
                "Unmount failure during recursive mount cleanup: {:?}, remaining mounts: {:?}",
                e, self.mounts
            );
        }
    }
}

// -----------------------------------------------------------------------------
