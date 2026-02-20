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
    cmdline: Vec<OsString>,
}

fn main() -> MainResult {
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    let cont = Container::new("test".into(), "/".into());

    FIXME!("114514");

    dbg!(cgroup::Limits::default().cpupercent(100).memory(0));

    Ok(())
}

pub fn chroot(root: &Path) -> MainResult {
    fs::chroot(root)?;
    env::set_current_dir("/")?;
    Ok(())
}
