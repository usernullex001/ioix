use crate::{cmds::Args, types::file::File};
#[derive(serde::Deserialize, serde::Serialize, Default)]
struct CargoPackage {
    repository: String,
    license: String,
    name: String,
    description: String,
    version: String,
}
#[derive(serde::Deserialize, serde::Serialize)]
struct CargoToml {
    package: CargoPackage,
}

pub fn run(args: &Args, file: &mut File) -> anyhow::Result<()> {
    if let Some(t) = &args.cmcd {
        match t.as_str() {
            "ioix-cargo" => {
                let mut ct: toml::Value = toml::from_str(&std::fs::read_to_string("Cargo.toml")?)
                    .unwrap_or(toml::Value::try_from(CargoPackage::default())?);
                let pkg = ct
                    .get_mut("package")
                    .and_then(toml::Value::as_table_mut)
                    .unwrap();
                pkg.insert("name".to_owned(), toml::Value::String(file.name.clone()));
                pkg.insert(
                    "description".to_owned(),
                    toml::Value::String(file.desc.clone()),
                );
                pkg.insert("version".to_owned(), toml::Value::String(file.ver.clone()));
                pkg.insert(
                    "repository".to_owned(),
                    toml::Value::String(file.repo.clone()),
                );
                pkg.insert(
                    "license".to_owned(),
                    toml::Value::String(file.license.clone()),
                );
                std::fs::write("Cargo.toml", toml::to_string_pretty(&ct)?)?;
            }
            "cargo-ioix" => {
                let ct: CargoToml =
                    toml::from_str(&std::fs::read_to_string("Cargo.toml")?).unwrap();
                let c = ct.package;
                file.desc = c.description;
                file.ver = c.version;
                file.name = c.name;
                file.license = c.license;
                file.repo = c.repository;
                std::fs::write(
                    args.file.clone(),
                    serde_json::to_string_pretty(&file).unwrap(),
                )?;
            }
            _ => {
                eprintln!("usage: -c (cargo|ioix)-(cargo|ioix)");
            }
        }
    } else {
        eprintln!("use -c >:(");
    }
    Ok(())
}
