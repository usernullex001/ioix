/*
 * soon...
 * init .... rust c++ c python ... template >:D
 * TEMPLATE MANAGER >:DDDDD
 * MASAON CMAKE .... -> ONE INTERFACE >:D
 * -> <-
 */
mod cmds;
mod mdls;
mod types;
// env(version) -> build.rs -> info.json ... boom >:D
pub const VERSION: &str = env!("version");
fn main() -> anyhow::Result<()> {
    let args = <cmds::Args as clap::Parser>::parse();
    let mut file = types::file::File::default();
    // or != ... \_(OvO)_/
    if args.cmd == cmds::Cmds::Init { /*lililili xD*/
    } else {
        file = mdls::file::read_file(&args.file);
    }
    cmds::runner::run(&mut file, &args)
}
