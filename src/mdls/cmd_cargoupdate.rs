use crate::{cmds::Args, types::file::File};

pub fn run(args: &Args, file: &mut File) -> anyhow::Result<()> {
    let mut ct: toml::Value = toml::from_str(&std::fs::read_to_string("Cargo.toml")?).unwrap();
    if let Some(t) = &args.cmcd {
        match t.as_str() {
            "cvtfv" => {
                ct["package"]["version"] = toml::Value::String(file.ver.to_string());
            }
            "fvtcv" => {
                file.ver = ct["package"]["version"].to_string();
            }
            "cdtfd" => {
                ct["package"]["description"] = toml::Value::String(file.desc.to_string());
            }
            "fdtcd" => {
                file.desc = ct["package"]["description"].to_string();
            }
            "cntfn" => {
                ct["package"]["name"] = toml::Value::String(file.name.to_string());
            }
            "fntcn" => {
                file.name = ct["package"]["name"].to_string();
            }
            _ => {
                eprintln!("usage: -c (first)t(second)");
            }
        }
    }
    std::fs::write("Cargo.toml", toml::to_string_pretty(&ct).unwrap())?;
    std::fs::write(
        args.file.clone(),
        serde_json::to_string_pretty(&file).unwrap(),
    )?;
    Ok(())
}
