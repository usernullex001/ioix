use crate::types::file::Filecmds;
pub enum OsType {
    #[cfg(unix)]
    Unix,
    #[cfg(windows)]
    Wind,
}
pub struct CmdParsed {
    pub cmd: String,
    pub os: OsType,
}
pub fn parse_cmds(t: &Filecmds) -> CmdParsed {
    let cmd;
    let os;
    #[cfg(unix)]
    {
        cmd = t.cmdunix.clone();
        os = OsType::Unix;
    }
    #[cfg(windows)]
    {
        cmd = t.cmdwind.clone();
        os = OsType::Wind;
    }
    if !t.desc.is_empty() {
        eprintln!("Desc:'{}'", t.desc);
    }
    if !t.error.is_empty() {
        eprintln!("Error:'{}'", t.error);
    }
    if !t.warn.is_empty() {
        eprintln!("Warn:'{}'", t.warn);
    }
    if cmd.is_empty() {
        eprintln!("Error:':/ koo koo commandesh? xD'");
        return CmdParsed {
            cmd: String::new(),
            os,
        };
    }
    CmdParsed { cmd, os }
}
pub fn run_cmd(t: &str, cmds: &[Filecmds]) {
    match cmds.iter().find(|dr| dr.name == t) {
        Some(t) => {
            let cmd = parse_cmds(t);
            if !cmd.cmd.is_empty() {
                let (nb, pc) = match cmd.os {
                    #[cfg(unix)]
                    OsType::Unix => ("sh", "-c"),
                    #[cfg(windows)]
                    OsType::Wind => ("cmd", "/C"),
                };
                let st = std::process::Command::new(nb)
                    .arg(pc)
                    .arg(cmd.cmd)
                    .status()
                    .unwrap();
                eprintln!("Status:{st}");
            }
        }
        None => {
            eprintln!("not found! :()");
        }
    }
}
