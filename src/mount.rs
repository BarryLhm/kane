use crate::*;

// FIXME: maybe use mount tree instead
#[derive(Debug, Default)]
pub struct Mounts {
    mounts: Vec<mount::MountEntry>,
}

bitflags! {
    #[derive(Debug)]
    pub struct Behavior: u8
    {
        const SKIP_IF_NOTARGET = 1 << 0;
        const LEAK_MOUNT = 1 << 1;
    }
}

#[derive(Debug, PartialEq)]
enum MountStatus {
    Idle,
    Mounted,
    Skipped,
}

#[derive(Debug)]
pub struct MountEntry {
    source: Option<PathBuf>,
    target: PathBuf,
    fstype: Option<CString>,
    mount_flags: MsFlags,
    unmount_flags: MntFlags,
    data: Option<CString>,
    behavior: Behavior,
    status: MountStatus,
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
            behavior: Behavior::empty(),
            status: MountStatus::Idle,
        }
    }
    // templates
    pub fn new_bind(source: PathBuf, target: PathBuf) -> Self {
        Self::new(target)
            .source(source)
            .add_mount_flags(MsFlags::MS_BIND)
    }
    pub fn new_tmpfs(target: PathBuf) -> Self {
        Self::new(target)
            .fstype(c"tmpfs".into())
            .source("tmpfs".into())
    }
    pub fn new_mask(target: PathBuf) -> Self {
        Self::new_tmpfs(target)
            .readonly(true)
            .data(c"size=0k".into())
            .add_behavior(Behavior::SKIP_IF_NOTARGET)
    }
    /// # Safety
    /// use only when /dev/null is accessible e.g. created in container or before changing root.
    pub unsafe fn new_mask_file(target: PathBuf) -> Self {
        Self::new_bind("/dev/null".into(), target)
            .readonly(true)
            .add_behavior(Behavior::SKIP_IF_NOTARGET)
    }
    pub fn new_ro_subtree(target: PathBuf) -> Self {
        Self::new_bind(target.clone(), target)
            .readonly(true)
            .recursive(true)
            .add_behavior(Behavior::SKIP_IF_NOTARGET)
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
    pub fn add_mount_flags(mut self, flags: MsFlags) -> Self {
        assert!(
            !flags.intersects(MsFlags::MS_REMOUNT | MsFlags::MS_MOVE),
            "Remounting and moving mounts are not supported.\nfaulty mount entry: {:?}\n",
            self
        );
        self.mount_flags.insert(flags);
        self
    }
    pub fn rm_mount_flags(mut self, flags: MsFlags) -> Self {
        self.mount_flags.remove(flags);
        self
    }
    pub fn add_unmount_flags(mut self, flags: MntFlags) -> Self {
        self.unmount_flags.insert(flags);
        self
    }
    pub fn rm_unmount_flags(mut self, flags: MntFlags) -> Self {
        self.unmount_flags.remove(flags);
        self
    }
    pub fn add_behavior(mut self, flags: Behavior) -> Self {
        self.behavior.insert(flags);
        self
    }
    pub fn rm_behavior(mut self, flags: Behavior) -> Self {
        self.behavior.remove(flags);
        self
    }
    // flag templates
    pub fn readonly(mut self, ro: bool) -> Self {
        self.mount_flags.set(MsFlags::MS_RDONLY, ro);
        self
    }
    pub fn leak_mount(mut self, leak: bool) -> Self {
        self.behavior.set(Behavior::LEAK_MOUNT, leak);
        self
    }
    pub fn recursive(mut self, rec: bool) -> Self {
        self.mount_flags.set(MsFlags::MS_REC, rec);
        self
    }
    // getters
    pub fn is_mounted(&self) -> bool {
        self.status == MountStatus::Mounted
    }
    // operations
    pub fn mount(&mut self) -> MountResult {
        assert!(!self.is_mounted(), "Cannot mount twice!\n{:?}\n", self);
        if self.behavior.contains(Behavior::SKIP_IF_NOTARGET) && self.target.is_dir() == false {
            self.status = MountStatus::Skipped;
            return Ok(());
        }
        nix::mount::mount(
            self.source.as_deref(),
            &self.target,
            self.fstype.as_deref(),
            self.mount_flags,
            self.data.as_deref(),
        )?;
        // bind + ro fix
        if self
            .mount_flags
            .contains(MsFlags::MS_BIND | MsFlags::MS_RDONLY)
        {
            nix::mount::mount(
                None::<&Path>,
                &self.target,
                None::<&CStr>,
                MsFlags::MS_REMOUNT | MsFlags::MS_BIND | MsFlags::MS_RDONLY,
                None::<&CStr>,
            )?;
        }
        self.status = MountStatus::Mounted;
        Ok(())
    }
    pub fn unmount(&mut self) -> MountResult {
        assert!(
            self.is_mounted(),
            "Cannot unmount when not mounted!\n{:?}\n",
            self
        );
        nix::mount::umount2(&self.target, self.unmount_flags)?;
        self.status = MountStatus::Idle;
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
        if self.behavior.contains(Behavior::LEAK_MOUNT) || !self.is_mounted() {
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
