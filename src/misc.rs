use crate::*;

#[macro_pub]
macro_rules! FIXME {
    ( $x: expr ) => {
        ceprintln!("<r!,s>FIXME!!</>[{}:{}] <y!,s>{}</>", file!(), line!(), $x,);
    };
}
/// ```
/// use kane::misc::Percent;
/// let a = Percent::from(42);
/// assert_eq!(a.get(),42);
/// ```
/// ``` should_panic
/// use kane::misc::Percent;
/// Percent::from(114);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Percent(u8);

impl From<u8> for Percent {
    fn from(value: u8) -> Self {
        assert!(value <= 100, "Too big value for percentage: {}\n", value);
        Self(value)
    }
}

impl From<Percent> for u8 {
    fn from(val: Percent) -> Self {
        val.0
    }
}
impl Percent {
    pub fn get(self) -> u8 {
        <Percent as Into<u8>>::into(self)
    }
}

pub fn detect_runtime() -> bool {
    macro_rules! detect {
        ($test: expr, $msg1 :expr, $msg2 :expr) => {
            log!(gettext!($msg1));
            if !$test {
                log!(gettext!($msg2));
                return false;
            }
        };
    }
    log!(gettext!(detecting_runtime));
    detect!(
        nix::unistd::access("/proc/self/ns/mnt", AccessFlags::F_OK).is_ok(),
        detecting_mntns,
        mntns_not_supported
    );
    detect!(
        matches!(
            _caps::has_cap(None, CapSet::Effective, Capability::CAP_SYS_ADMIN),
            Ok(true)
        ),
        detecting_caps,
        caps_insufficient
    );
    log!(gettext!(runtime_ok));
    true
}
