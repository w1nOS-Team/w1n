use crate::commands::compile::Package;
use std::fs;
use std::io::Cursor;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const BIN: &str = "/programs";
const CONF: &str = "/config";

pub fn ins(url: &str) {
    let agent = reqwest::blocking::Client::builder()
        .user_agent("w1n package-manager")
        .build()
        .unwrap();

    let file = match agent.get(url).send() {
        Ok(v) => match v.bytes() {
            Ok(v) => v,
            Err(e) => {
                println!("{}", e);
                return;
            }
        },
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let bytes = Cursor::new(file);
    let mut zip = match zip::ZipArchive::new(bytes) {
        Ok(v) => v,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let i = Package::new(match zip.by_name("PKGBIO") {
        Ok(mut v) => {
            let mut res = String::new();
            v.read_to_string(&mut res).unwrap();
            res
        }
        Err(e) => panic!("{}", e),
    });

    let code = i.get();

    for line in code {
        if line.starts_with('$') {
            let mut path = PathBuf::from(BIN);

            let file = match zip.by_name(&line[1..]) {
                Ok(mut v) => {
                    let mut buf: Vec<u8> = Vec::new();
                    v.read_to_end(&mut buf).unwrap();
                    path.push(v.enclosed_name().unwrap());
                    buf
                }
                Err(_) => continue,
            };

            fs::write(&path, file).unwrap();

            let mut perm = fs::metadata(&path).unwrap().permissions();
            perm.set_mode(0o755);
            fs::set_permissions(&path, perm).unwrap();

            println!("Package: {}", &line[1..]);
        } else if line.contains("->") {
            let lines: Vec<&str> = line.split("->").collect();
            let mut path: PathBuf = match lines[1].trim() {
                "bin" => PathBuf::from(BIN),
                "conf" => PathBuf::from(CONF),
                _ => continue,
            };
            path.push(&lines[0].trim());

            let file = match zip.by_name(&lines[0].trim()) {
                Ok(mut v) => {
                    let mut buf: Vec<u8> = Vec::new();
                    v.read_to_end(&mut buf).unwrap();
                    buf
                }
                Err(_) => continue,
            };

            fs::write(&path, file).unwrap();
            println!("move {} to {}", &lines[0].trim(), &path.to_str().unwrap());
        }
    }
    println!("Package installed!");
}
