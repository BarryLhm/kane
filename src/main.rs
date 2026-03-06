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
    let mut cont = Container::new("test".into(), &cli.root);

    cont.seccomp_rules
        .add("mount", seccomp::ScmpAction::KillProcess);

    cont.env.set(CString::new("a")?, CString::new("a")?);

    dbg!(&cont);
    dbg!(cont.env.to_exec_array());
    FIXME!("Eliminate unnecessary pubs!!");
    cont.run()?;
    Ok(())
}
