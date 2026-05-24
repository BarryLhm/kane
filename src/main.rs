#![allow(unused)]

use auto_allocator;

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
    #[arg(default_value_t = 100u8)]
    test: u8,
    cmdline: Vec<OsString>,
}

fn main() -> MainResult {
    // unsafe { setlang(Lang::machine) };
    unsafe { setlang(Lang::zh_CN) };
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    let mut cont = Container::new("test".into(), &cli.root);

    cont.seccomp_rules
        .set("mount", seccomp::ScmpAction::KillProcess)?;
    cont.env.insert(c"a".into(), c"a".into());

    let p = PathBuf::from("aaa\0bbb");
    dbg!(p);
    FIXME!("Eliminate unnecessary pubs!!");
    FIXME!("Implement specified errors!!");
    _caps::drop(None, CapSet::Effective, Capability::CAP_SYS_NICE)?;
    dbg!(WORKDIR);
    cont.run()?;
    Ok(())
}
