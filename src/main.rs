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
    cmdline: Vec<OsString>,
}

fn main() -> MainResult {
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    let cont = Container::new("test".into(), "/".into());

    dbg!(cgroup::Limits::default().cpupercent(101).memory(0));
    //chroot(&cont.root)?;
    //	cgroup::v1::v1();

    Ok(())
}

pub fn chroot(root: &Path) -> MainResult {
    fs::chroot(root)?;
    env::set_current_dir("/")?;
    Ok(())
}
