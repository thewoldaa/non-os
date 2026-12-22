//! Deteksi hardware dari sysfs dan pencocokan profil seri laptop.
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind { Ethernet, Wireless, Bluetooth }

#[derive(Debug)]
pub struct Device {
    pub bus: &'static str,
    pub vendor: String,
    pub product: String,
    pub kind: Kind,
    pub driver: Option<String>,
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn driver_of(p: &Path) -> Option<String> {
    let target = fs::read_link(p.join("driver")).ok()?;
    Some(target.file_name()?.to_string_lossy().into_owned())
}

fn entries(p: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}

/// Perangkat jaringan PCI (kelas 0x02xxxx, 0x0d11xx) dan Bluetooth USB (e0/01/01).
pub fn scan(sys: &Path) -> Vec<Device> {
    let mut out = Vec::new();
    for d in entries(&sys.join("bus/pci/devices")) {
        let class = u32::from_str_radix(read(&d.join("class")).trim_start_matches("0x"), 16).unwrap_or(0);
        let kind = match class >> 8 {
            0x0200 => Kind::Ethernet,
            0x0280 => Kind::Wireless,
            0x0d11 => Kind::Bluetooth,
            _ => continue,
        };
        out.push(Device {
            bus: "PCI",
            vendor: read(&d.join("vendor")).trim_start_matches("0x").to_string(),
            product: read(&d.join("device")).trim_start_matches("0x").to_string(),
            kind,
            driver: driver_of(&d),
        });
    }
    let usb = sys.join("bus/usb/devices");
    for i in entries(&usb) {
        let name = i.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let Some((parent, _)) = name.split_once(':') else { continue };
        let bt = read(&i.join("bInterfaceClass")) == "e0"
            && read(&i.join("bInterfaceSubClass")) == "01"
            && read(&i.join("bInterfaceProtocol")) == "01";
        if !bt { continue; }
        let p = usb.join(parent);
        let (vendor, product) = (read(&p.join("idVendor")), read(&p.join("idProduct")));
        if out.iter().any(|d| d.bus == "USB" && d.vendor == vendor && d.product == product) { continue; }
        out.push(Device { bus: "USB", vendor, product, kind: Kind::Bluetooth, driver: driver_of(&i) });
    }
    out
}

/// Antarmuka jaringan yang sudah hidup, termasuk adapter USB dan tethering.
pub fn interfaces(sys: &Path) -> Vec<(String, Kind, String)> {
    entries(&sys.join("class/net"))
        .into_iter()
        .filter_map(|p| {
            let driver = driver_of(&p.join("device"))?;
            let wifi = p.join("wireless").exists() || p.join("phy80211").exists();
            let name = p.file_name()?.to_string_lossy().into_owned();
            Some((name, if wifi { Kind::Wireless } else { Kind::Ethernet }, driver))
        })
        .collect()
}

pub fn dmi(sys: &Path) -> (String, String) {
    (read(&sys.join("class/dmi/id/sys_vendor")), read(&sys.join("class/dmi/id/product_name")))
}

#[derive(Debug, Default)]
pub struct Profile {
    pub id: String,
    pub nama: String,
    pub modul: Vec<String>,
    pub dmi_vendor: String,
    pub dmi_product: String,
    pub teruji: bool,
}

/// Subset TOML: `kunci = "teks"`, `kunci = ["a", "b"]`, `kunci = true`.
pub fn parse_profile(text: &str) -> Result<Profile, String> {
    let mut p = Profile::default();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let (k, v) = line.split_once('=').ok_or_else(|| format!("baris {}: tanpa '='", n + 1))?;
        let v = v.trim();
        let s = v.trim_matches('"').to_string();
        match k.trim() {
            "id" => p.id = s,
            "nama" => p.nama = s,
            "dmi_vendor" => p.dmi_vendor = s,
            "dmi_product" => p.dmi_product = s,
            "teruji" => p.teruji = v == "true",
            "modul" => {
                p.modul = v.trim_matches(['[', ']'])
                    .split(',')
                    .map(|m| m.trim().trim_matches('"').to_string())
                    .filter(|m| !m.is_empty())
                    .collect();
                // Nama modul diteruskan ke modprobe: hanya huruf, angka, '_' dan '-'.
                if let Some(bad) = p.modul.iter().find(|m| {
                    m.starts_with('-') || !m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                }) {
                    return Err(format!("nama modul tidak sah: {bad}"));
                }
            }
            other => return Err(format!("baris {}: kunci tidak dikenal '{other}'", n + 1)),
        }
    }
    if p.id.is_empty() { return Err("profil tanpa id".into()); }
    Ok(p)
}

/// Pilihan eksplisit (`non.profile=ID`) menang; selain itu cocokkan DMI yang sudah diisi.
pub fn choose<'a>(all: &'a [Profile], forced: Option<&str>, vendor: &str, product: &str) -> Option<&'a Profile> {
    if let Some(id) = forced {
        if let Some(p) = all.iter().find(|p| p.id == id) { return Some(p); }
    }
    all.iter()
        .find(|p| {
            !p.dmi_vendor.is_empty() && !p.dmi_product.is_empty()
                && p.dmi_vendor.eq_ignore_ascii_case(vendor) && p.dmi_product.eq_ignore_ascii_case(product)
        })
        .or_else(|| all.iter().find(|p| p.id == "universal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn put(root: &Path, file: &str, text: &str) {
        let p = root.join(file);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    #[test]
    fn finds_wifi_with_and_without_driver() {
        let r = std::env::temp_dir().join(format!("nonhw-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        for (slot, dev) in [("0000:01:00.0", "0x0608"), ("0000:02:00.0", "0x9999")] {
            let base = format!("bus/pci/devices/{slot}");
            put(&r, &format!("{base}/class"), "0x028000\n");
            put(&r, &format!("{base}/vendor"), "0x14c3\n");
            put(&r, &format!("{base}/device"), &format!("{dev}\n"));
        }
        symlink("/x/drivers/mt7921e", r.join("bus/pci/devices/0000:01:00.0/driver")).unwrap();
        let found = scan(&r);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].driver.as_deref(), Some("mt7921e"));
        assert_eq!(found[1].driver, None);
        assert_eq!(found[1].kind, Kind::Wireless);
        fs::remove_dir_all(r).unwrap();
    }

    #[test]
    fn profile_choice_and_rejects_bad_module() {
        let u = parse_profile("id = \"universal\"\nmodul = []").unwrap();
        let a = parse_profile("id = \"a\"\nmodul = [\"mt7921e\"]\ndmi_vendor = \"V\"\ndmi_product = \"P\"").unwrap();
        let all = [u, a];
        assert_eq!(choose(&all, None, "v", "p").unwrap().id, "a");
        assert_eq!(choose(&all, None, "x", "y").unwrap().id, "universal");
        assert_eq!(choose(&all, Some("a"), "x", "y").unwrap().id, "a");
        assert!(parse_profile("id = \"z\"\nmodul = [\"-r\"]").is_err());
        assert!(parse_profile("id = \"z\"\nmodul = [\"a b\"]").is_err());
    }
}
