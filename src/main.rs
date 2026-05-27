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
    // unsafe { setlang(Lang::machine) };
    unsafe { setlang(Lang::zh_CN) };
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    let mut cont = Container::new("test".into(), &cli.root);
    unsafe { _env::remove_var("LD_PRELOAD") };
    cont.spawn(|| {
        std::os::unix::fs::chroot(&cont.root);
        _env::set_current_dir("/");
        for entry in _fs::read_dir("/usr/bin")? {
            dbg!(entry?);
        }
        dbg!(nix::unistd::execve(c"/bin/sh", &[c"sh"], &[c"a=b"]));
        println!("a");
        Ok(())
    });
    let mut a = 1;
    println!(
        "{},{}",
        {
            a += 1;
            a
        },
        {
            a += 1;
            a
        }
    );
    cont.exec = "/bin/sh".into();
    cont.seccomp_rules
        .set("mount", seccomp::ScmpAction::KillProcess)?;
    cont.env.insert(c"a".into(), c"a".into());

    FIXME!("Eliminate unnecessary pubs!!");
    FIXME!("Implement specified errors!!");
    _caps::drop(None, CapSet::Effective, Capability::CAP_SYS_NICE)?;
    //    cont.run()?;
    Ok(())
}
