use std::path::Path;

use crate::VERSION;
use crate::cmds::Args;
use crate::cmds::Cmds;
use crate::mdls::parsecmd::{parse_cmds, run_cmd};
use crate::types::file::File;
pub fn run(file: &mut File, args: &Args) -> anyhow::Result<()> {
    match &args.cmd {
        Cmds::Version => {
            println!("{VERSION}");
        }
        Cmds::Name => {
            println!("name of project is '{}'", file.name);
        }
        Cmds::Fullname => {
            println!("full name of project is '{}'", file.fullname);
        }
        Cmds::Lang => {
            println!("language of project is '{}'", file.lang);
        }
        Cmds::Bs => {
            println!("build system of project is '{}'", file.buildsystem);
        }
        Cmds::Team => {
            println!("team of project is '{}'", file.teamname);
        }
        Cmds::Ver => {
            println!("version of project is '{}'", file.ver);
        }
        Cmds::Address => {
            println!("address of project is '{}'", file.address);
        }
        Cmds::Usemator => {
            println!("{}", serde_json::to_string_pretty(&file.users)?);
        }
        Cmds::Users => {
            for u in &file.users {
                println!("--{}={}::{}:", u.id, u.rank, u.name);
                println!("{}", u.desc);
            }
        }
        Cmds::Desc => {
            println!("desc of project is '{}'", file.desc);
        }
        Cmds::CargoUpdate => {
            crate::mdls::cmd_cargoupdate::run(args, file)?;
        }
        Cmds::Viv => {
            file.version = file.ver.clone();
            std::fs::write(&args.file, serde_json::to_string_pretty(&file)?)?;
        }
        Cmds::Cmd => {
            if let Some(t) = &args.cmcd {
                match file.cmds.iter().find(|dr| dr.name == *t) {
                    Some(t) => {
                        println!("{}", parse_cmds(t).cmd);
                    }
                    None => {
                        eprintln!("not Found! :(");
                    }
                }
            }
        }
        Cmds::Runcmd => {
            if let Some(t) = &args.cmcd {
                run_cmd(t, &file.cmds);
            }
        }
        Cmds::Build => {
            run_cmd("build", &file.cmds);
        }
        Cmds::Detect => {
            println!(
                r"Project:
name:{}
fullname:{}
lang:{}
buildSystem:{}
version:{}
team:{}
address:{}
desc:{}
",
                file.name,
                file.fullname,
                file.lang,
                file.buildsystem,
                file.ver,
                file.teamname,
                file.address,
                file.desc
            );
        }
        Cmds::Init => {
            let file = File {
                magic: "IOIX".into(),
                version: VERSION.into(),
                teamname: std::env::var("USER")
                    .or_else(|_| std::env::var("USERNAME"))
                    .unwrap_or_else(|_| "unknown".into()),
                // linux: USER | windows: USERNAME | xDDDDD
                ..Default::default()
            };
            std::fs::write(&args.file, &serde_json::to_string_pretty(&file)?)?;
        }
        Cmds::License => {
            println!("license of project is {}", file.license);
        }
        Cmds::Repo => {
            println!("repo of project is {}", file.repo);
        }
        Cmds::OpenRepo => {
            println!("open '{}'? [y|n]", file.repo);
            let mut a = String::new();
            std::io::stdin().read_line(&mut a)?;
            let a = a.trim();
            if a != "y" {
                return Ok(());
            }
            open::that(&file.repo)?;
        }
        Cmds::BookBuild => {
            let m = mdbook_driver::MDBook::load(file.book.as_ref().unwrap().path.clone())?;
            m.build()?;
        }
        Cmds::BookRun => {
            let path = Path::new(&file.book.as_ref().unwrap().path);
            let m = mdbook_driver::MDBook::load(path)?;
            m.build()?;
            open::that(path.join("book").join("index.html"))?;
        }
    }
    Ok(())
}
