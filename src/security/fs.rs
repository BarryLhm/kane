use crate::*;

pub static MASK_DIRS: &[&str] = &["proc/scsi", "sys/firmware", "sys/fs/pstore"];
pub static MASK_FILES: &[&str] = &["proc/keys", "proc/timer_list"];
pub static RO_PATHS: &[&str] = &[
    "proc/asound",
    "proc/bus",
    "proc/fs",
    "proc/irq",
    "proc/sys",
    "proc/sysrq-trigger",
];

#[derive(Debug, Default)]
pub struct FsMasks {
    masks: Vec<mount::MountEntry>,
}

impl FsMasks {
    pub(super) fn add_defaults(&mut self, root: &Path) -> &mut Self {
        self.masks.extend(
            MASK_DIRS
                .iter()
                .map(|path| mount::MountEntry::new_mask(root.join(path)))
                .chain(
                    MASK_FILES
                        .iter()
                        .map(|path| unsafe { mount::MountEntry::new_mask_file(root.join(path)) }),
                )
                .chain(
                    RO_PATHS
                        .iter()
                        .map(|path| mount::MountEntry::new_ro_subtree(root.join(path))),
                ),
        );
        self
    }
    pub fn add(&mut self, mask: mount::MountEntry) {
        self.masks.push(mask);
    }
}

/*
tmpfs on /etc/resolv.conf type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
tmpfs on /etc/hosts type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
shm on /dev/shm type tmpfs (rw,nosuid,nodev,noexec,relatime,size=64000k,uid=1000,gid=1000)
tmpfs on /run/.containerenv type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
tmpfs on /etc/hostname type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
//ign overlay on / type overlay (rw,relatime,lowerdir=/home/barrylhm/.local/share/containers/storage/overlay/l/MBILQ65HBKBKVTC6W3MCEIUTIA:/home/barrylhm/.local/share/containers/storage/overlay/l/6J6MJKUQM6W24F5HQRGMZC4MTZ:/home/barrylhm/.local/share/containers/storage/overlay/l/VVBRGU44VUOJOGRPMPJ7SQVKHC:/home/barrylhm/.local/share/containers/storage/overlay/l/VAHVANO665RSJF2EXDEFPC6P24:/home/barrylhm/.local/share/containers/storage/overlay/l/5LIFFZZGDW643E2P6YE2UIYQAO:/home/barrylhm/.local/share/containers/storage/overlay/l/QN2C6EFZY27VHCHZUP4TTLMP5Q,upperdir=/home/barrylhm/.local/share/containers/storage/overlay/74a897e959b93f1bbbeb4df2841e433566d13641261624b5f910ed19ee18a172/diff,workdir=/home/barrylhm/.local/share/containers/storage/overlay/74a897e959b93f1bbbeb4df2841e433566d13641261624b5f910ed19ee18a172/work,redirect_dir=nofollow,uuid=on,fsync=volatile,userxattr)

proc on /proc type proc (rw,nosuid,nodev,noexec,relatime)
tmpfs on /dev type tmpfs (rw,nosuid,size=65536k,mode=755,uid=1000,gid=1000)
sysfs on /sys type sysfs (ro,nosuid,nodev,noexec,relatime)
devpts on /dev/pts type devpts (rw,nosuid,noexec,relatime,gid=100004,mode=620,ptmxmode=666)
mqueue on /dev/mqueue type mqueue (rw,nosuid,nodev,noexec,relatime)
cgroup2 on /sys/fs/cgroup type cgroup2 (ro,nosuid,nodev,noexec,relatime,nsdelegate,memory_recursiveprot)

//dev
udev on /dev/null type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/zero type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/full type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/tty type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/random type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/urandom type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)

//ok
// mask
udev on /proc/keys type devtmpfs (ro,nosuid,relatime,size=774568k,nr_inodes=193642,mode=755)
tmpfs on /proc/scsi type tmpfs (ro,relatime,size=0k,uid=1000,gid=1000)
udev on /proc/timer_list type devtmpfs (ro,nosuid,relatime,size=774568k,nr_inodes=193642,mode=755)
tmpfs on /sys/firmware type tmpfs (ro,relatime,size=0k,uid=1000,gid=1000)
tmpfs on /sys/fs/selinux type tmpfs (ro,relatime,size=0k,uid=1000,gid=1000)

// ok
//ro
proc on /proc/asound type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/bus type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/fs type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/irq type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/sys type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/sysrq-trigger type proc (ro,nosuid,nodev,noexec,relatime)
*/
