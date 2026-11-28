pub mod runner;
#[derive(clap::Subcommand, PartialEq, Eq)]
pub enum Cmds {
    Version,
    Name,
    Fullname,
    Lang,
    Bs,
    Team,
    Ver,
    Address,
    Users,
    /// Users + Terminator(video) xDDDDDDDDDD
    Usemator,
    Desc,
    Cmd,
    Runcmd,
    Detect,
    CargoUpdate,
    /// Version Is Ver xD
    Viv,
    Init,
    Build,
    License,
    Repo,
    OpenRepo,
    BookRun,
    BookBuild,
}
#[derive(clap::Parser)]
#[command(
    name="ioix",
    version=super::VERSION,
    about="Project metadata tool"
)]
pub struct Args {
    #[arg(short, default_value = "info.json")]
    pub file: String,
    #[arg(short)]
    pub cmcd: Option<String>,
    #[command(subcommand)]
    pub cmd: Cmds,
}
