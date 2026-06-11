#![allow(unused)]

use clap::Parser;

use kane::*;

mod include;
use include::*;

#[derive(Debug, Parser)]
#[command(version)]
struct Cli {
    /// Container root
    #[arg(default_value_os_t = PathBuf::from("/"))]
    root: PathBuf,
    cmdline: Vec<std::ffi::OsString>,
}

fn main() -> MainResult {
    // unsafe { setlang(Lang::machine) };
    unsafe { setlang(Lang::zh_CN) };
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    unsafe { _env::remove_var("LD_PRELOAD") };
    FIXME!("Eliminate unnecessary pubs!!");
    FIXME!("Implement specified errors!!");
    _caps::drop(None, CapSet::Effective, Capability::CAP_SYS_NICE)?;

    let mut cont = Container::new("test".into(), &cli.root)?;
    let masks = dbg!(container::mount_masks(&PathBuf::from(&cont.root)));
    cont.exec = "/bin/sh".into();
    cont.seccomp_rules
        .set("mount", seccomp::ScmpAction::KillProcess)?;
    cont.env.insert(c"a".into(), c"a".into());
    cont.run()?;
    Ok(())
}
