use crate::VERSION;
use crate::types::file::*;
pub fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.split('.')
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Vec<u32>>()
        .cmp(
            &b.split('.')
                .map(|x| x.parse::<u32>().unwrap())
                .collect::<Vec<u32>>(),
        )
}
pub fn read_file(filename: &str) -> crate::types::file::File {
    let file: crate::types::file::File =
        serde_json::from_str(&std::fs::read_to_string(&filename).unwrap()).unwrap();
    if file.magic != "IOIX" {
        eprintln!("Bro really gave me this instead of the IOIX file 💀");
    }
    if version_cmp(&file.version, VERSION) == std::cmp::Ordering::Less {
        eprintln!(
            "Dude, can you make your words a bit more classy? You're running an outdated version. :D"
        );
    } else if version_cmp(&file.version, VERSION) == std::cmp::Ordering::Greater {
        eprintln!("Oooo, I'm aging over here, dude. Time for an update. :D");
    } else if file.version != VERSION {
        eprintln!("Bro, I have no idea what this version even means. :D");
    } else {
        return file;
    }
    std::process::exit(-1);
}
