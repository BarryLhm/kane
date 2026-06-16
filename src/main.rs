#![allow(unused)]

use clap::Parser;

use kane::*;

mod include;
use include::*;

use nix::errno::Errno;

#[derive(Debug, Parser)]
#[command(version)]
struct Cli {
    /// Container root
    #[arg(default_value_os_t = PathBuf::from("/"))]
    root: PathBuf,
    #[arg(long)]
    dump_container: bool,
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
    cont.exec = "/bin/sh".into();
    container::mount_masks(&PathBuf::from(&cont.root));
    cont.seccomp.add_rule(
        seccomp::scmpcall!("mount")?,
        ScmpAction::Errno(Errno::ENOSYS as i32),
    );
    cont.env.insert(c"a".into(), c"a".into());

    if cli.dump_container {
        dbg!(&cont);
    }
    cont.run()?;
    Ok(())
}
