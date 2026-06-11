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
    mount_flags: MsFlags,
    unmount_flags: MntFlags,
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
            mount_flags: MsFlags::empty(),
            unmount_flags: MntFlags::MNT_DETACH,
            data: None,
            mounted: false,
            unmount_on_drop: true,
        }
    }
    // templates
    pub fn new_bind(source: PathBuf, target: PathBuf) -> Self {
        Self::new(target)
            .source(source)
            .add_mount_flags(MsFlags::MS_BIND)
    }
    pub fn new_mask(target: PathBuf) -> Self {
        Self::new_tmpfs(target)
            .readonly(true)
            .data(c"size=0k".into())
    }
    /// # Safety
    /// use only when /dev/null is accessible e.g. created in container or before changing root.
    pub unsafe fn new_mask_file(target: PathBuf) -> Self {
        Self::new_bind("/dev/null".into(), target).readonly(true)
    }
    pub fn new_ro_subtree(target: PathBuf) -> Self {
        Self::new_bind(target.clone(), target)
            .readonly(true)
            .recursive(true)
    }
    pub fn new_tmpfs(target: PathBuf) -> Self {
        Self::new(target)
            .fstype(c"tmpfs".into())
            .source("tmpfs".into())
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
    pub fn add_mount_flags(mut self, flags: MsFlags) -> Self {
        self.mount_flags.insert(flags);
        self
    }
    pub fn add_unmount_flags(mut self, flags: MntFlags) -> Self {
        self.unmount_flags.insert(flags);
        self
    }
    pub fn rm_mount_flags(mut self, flags: MsFlags) -> Self {
        self.mount_flags.remove(flags);
        self
    }
    pub fn rm_unmount_flags(mut self, flags: MntFlags) -> Self {
        self.unmount_flags.remove(flags);
        self
    }
    // flag templates
    pub fn readonly(mut self, ro: bool) -> Self {
        self.mount_flags.set(MsFlags::MS_RDONLY, ro);
        self
    }
    pub fn recursive(mut self, rec: bool) -> Self {
        self.mount_flags.set(MsFlags::MS_REC, rec);
        self
    }
    // operations
    pub fn mount(&mut self) -> MountResult {
        assert!(!self.mounted, "Cannot mount twice!\n{:?}\n", self);
        nix::mount::mount(
            self.source.as_deref(),
            &self.target,
            self.fstype.as_deref(),
            self.mount_flags,
            self.data.as_deref(),
        )?;
        self.mounted = true;
        Ok(())
    }
    pub fn unmount(&mut self) -> MountResult {
        assert!(
            self.mounted,
            "Cannot unmount when not mounted!\n{:?}\n",
            self
        );
        nix::mount::umount2(&self.target, self.unmount_flags)?;
        self.mounted = false;
        Ok(())
    }
}

impl Mounts {
    pub fn add(&mut self, entry: MountEntry) -> &mut Self {
        self.mounts.push(entry);
        self
    }
    pub fn mount_all(&mut self) -> MountResult {
        for i in &mut self.mounts {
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

type MountResult = Result<(), MountError>;
impl Error for MountError {}

#[derive(Debug)]
pub enum MountError {
    NixError(NixError),
}

impl Display for MountError {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        match self {
            Self::NixError(err) => err.fmt(f),
        }
    }
}

impl From<NixError> for MountError {
    fn from(err: NixError) -> Self {
        Self::NixError(err)
    }
}
