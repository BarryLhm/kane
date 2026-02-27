#![allow(unused)]

use clap::Parser;

use kane::*;

mod internal;
use internal::*;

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
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    let mut cont = Container::new("test".into(), "/".into());

    cont.seccomp_rules
        .add("read", seccomp::ScmpAction::KillProcess);

    dbg!(cont);
    FIXME!("114514");
    Ok(())
}

pub fn chroot(root: &Path) -> MainResult {
    fs::chroot(root)?;
    env::set_current_dir("/")?;
    Ok(())
}
