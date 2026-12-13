mod commands;
use std::collections::HashMap;

use befli::{Core, Value};
use commands::install::ins;
use equ::{Core as eCore, Types};

fn main() {
    let mut fl = befli::new();
    let conf = equ::new("packages.conf").load().unwrap();

    let ins_f = fl
        .add("--install")
        .add_alias("ins")
        .add_alias("-i")
        .set_bio("Install package")
        .set_value(1)
        .key();

    match fl.parse(&ins_f) {
        Ok(v) => {
            let name = v[0].to_lowercase();
            let hm: HashMap<String, Types> = conf
                .into_iter()
                .map(|(k, v)| (k.to_lowercase(), v))
                .collect();

            let package = match hm.get(&name) {
                Some(v) => {
                    if let equ::Types::String(val) = v {
                        val
                    } else {
                        return;
                    }
                }
                None => {
                    println!("w1n: package not found");
                    return;
                }
            };

            ins(package);
        }
        Err(e) => match e.types {
            befli::ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    fl.gen_help(befli::Colors::Meta);
}
