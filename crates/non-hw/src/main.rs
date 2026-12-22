use non_hw::*;
use std::{fs, path::Path, process::Command};

fn profiles(dir: &str) -> Vec<Profile> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().extension().is_none_or(|x| x != "toml") { continue; }
        match fs::read_to_string(e.path()).map_err(|e| e.to_string()).and_then(|t| parse_profile(&t)) {
            Ok(p) => out.push(p),
            Err(err) => eprintln!("non-hw: {}: {err}", e.path().display()),
        }
    }
    out
}

fn main() {
    let sys = Path::new("/sys");
    let (vendor, product) = dmi(sys);
    let all = profiles("/etc/non/profiles");
    let cmdline = fs::read_to_string("/proc/cmdline").unwrap_or_default();
    let forced = cmdline.split_whitespace().find_map(|a| a.strip_prefix("non.profile="));
    let chosen = choose(&all, forced, &vendor, &product);

    match std::env::args().nth(1).as_deref() {
        Some("load") => {
            for m in chosen.map(|p| p.modul.as_slice()).unwrap_or_default() {
                if !Command::new("modprobe").arg(m).status().is_ok_and(|s| s.success()) {
                    eprintln!("non-hw: modul {m} gagal dimuat");
                }
            }
        }
        None | Some("report") => {
            println!("Komputer : {vendor} / {product}");
            println!("Profil   : {}", chosen.map_or("-", |p| p.id.as_str()));
            for d in scan(sys) {
                let drv = d.driver.as_deref().unwrap_or("BELUM ADA DRIVER");
                println!("{:<4} {}:{}  {:?}  {drv}", d.bus, d.vendor, d.product, d.kind);
            }
            let ifs = interfaces(sys);
            for (name, kind, drv) in &ifs { println!("Jaringan : {name} ({kind:?}, {drv})"); }
            if ifs.is_empty() { println!("Tidak ada antarmuka jaringan. Coba adapter USB-LAN atau tethering HP."); }
        }
        Some(_) => {
            eprintln!("pakai: non-hw [report|load]");
            std::process::exit(2);
        }
    }
}
