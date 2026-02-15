use clap::Parser;

use kane::*;

#[derive(Debug, Parser)]
#[command(version)]
struct Cli {
    /// Container root
    #[arg(default_value_os_t = PathBuf::from("/"))]
    root: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    println!("Args: {:?}", cli);
    let cont = Container {
        root: cli.root,
        cmdline: vec!["".to_string()],
    };
    chroot(&cont.root)?;
    cgroup::test();
    //	cgroup::v1::v1();
    Ok(())
}
