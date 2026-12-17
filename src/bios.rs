//! Diagnose > BIOS: firmware read-out, the maker's download page, suggested settings. Writes nothing:
//! Windows cannot change firmware settings on a consumer board, so this page reads, explains and gets you there.
use crate::app::{App, Dialog, Pending, APP_NAME, VERSION};
use crate::pages::state_row;
use crate::theme::{self, *};
use crate::theme::Kind as Btn;
use crate::native;
use eframe::egui::{self, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Default, Clone, Debug)]
pub struct Target {
    pub url: String,          // best guess at this exact board's BIOS download page
    pub search_url: String,   // always works: a search limited to the maker's own site
    pub name: String,         // what we think the product is called
    pub site: Option<String>, // whose site it is
    pub exact: bool,          // true = url is a deep link built from the maker's URL pattern
    pub clip: String,         // text worth having on the clipboard for that site (a service tag)
    pub hint: String,         // one line on what to do when the page opens
}

// ---------------------------------------------------------------- the maker's page for this board

const GENERIC: &[&str] = &["system product name", "to be filled by o.e.m.", "default string", "system version", "system manufacturer", "not applicable", "none", "oem", "all series", "invalid", "type1productconfigid"];
/// maker pattern -> support domain, for the brands that get a site search rather than a deep link
const SITES: &[(&[&str], &str)] = &[
    (&["BIOSTAR"], "biostar.com.tw"), (&["NZXT"], "nzxt.com"), (&["EVGA"], "evga.com"), (&["Colorful"], "colorful.cn"),
    (&["Supermicro", "Super Micro"], "supermicro.com"), (&["ECS", "Elitegroup"], "ecs.com.tw"), (&["MAXSUN"], "maxsun.com.cn"),
    (&["Sapphire"], "sapphiretech.com"), (&["Acer", "Gateway", "Packard"], "acer.com"), (&["Razer"], "razer.com"), (&["Samsung"], "samsung.com"),
    (&["LG Electronics"], "lg.com"), (&["HUAWEI", "HONOR"], "huawei.com"), (&["Framework"], "frame.work"), (&["MEDION"], "medion.com"),
    (&["FUJITSU"], "fujitsu.com"), (&["Dynabook", "TOSHIBA"], "dynabook.com"), (&["Microsoft"], "microsoft.com"), (&["Intel"], "intel.com"),
];

fn esc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() { if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { o.push(b as char); } else { o.push_str(&format!("%{b:02X}")); } }
    o
}
fn search(q: &str) -> String { format!("https://www.google.com/search?q={}", esc(q)) }
fn is_generic(s: &str) -> bool { s.trim().is_empty() || GENERIC.contains(&s.trim().to_lowercase().as_str()) }
fn clean(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
fn has(s: &str, pats: &[&str]) -> bool { let l = s.to_lowercase(); pats.iter().any(|p| l.contains(&p.to_lowercase())) }
/// "MS-7C91": MSI's internal board number, which is not a product name
fn ms_code(s: &str) -> bool { let b = s.as_bytes(); b.len() == 7 && s.is_ascii() && s[..3].eq_ignore_ascii_case("MS-") && b[3..].iter().all(|c| c.is_ascii_alphanumeric()) }
/// "G513QM", "FX506HM": one to four letters, at least three digits, then letters or digits
fn asus_code(s: &str) -> bool {
    let b = s.as_bytes();
    let letters = b.iter().take_while(|c| c.is_ascii_alphabetic()).count();
    if !(1..=4).contains(&letters) { return false; }
    let digits = b[letters..].iter().take_while(|c| c.is_ascii_digit()).count();
    digits >= 3 && b[letters..].iter().all(|c| c.is_ascii_alphanumeric())
}

#[allow(clippy::too_many_arguments)]
pub fn resolve(bb_maker: &str, bb_product: &str, sys_maker: &str, sys_model: &str, sys_version: &str, serial: &str, laptop: bool, amd_cpu: bool) -> Target {
    let (bb_maker, bb_product, sys_maker, sys_model, sys_version) = (clean(bb_maker), clean(bb_product), clean(sys_maker), clean(sys_model), clean(sys_version));
    let mut t = Target::default();

    // ---- branded PCs and laptops: the support site is keyed on the machine, not the board
    if has(&sys_maker, &["Dell", "Alienware"]) {
        t.name = format!("Dell {sys_model}"); t.site = Some("Dell".into()); t.url = "https://www.dell.com/support/home/".into(); t.clip = serial.to_owned();
        t.hint = if serial.is_empty() { "Enter the Service Tag from the sticker on the PC, then Drivers & Downloads > BIOS." } else { "Paste the Service Tag (it is on your clipboard) into the search box, then Drivers & Downloads > BIOS." }.into();
        t.search_url = search(&format!("\"{sys_model}\" BIOS site:dell.com")); return t;
    }
    if sys_maker.eq_ignore_ascii_case("HP") || has(&sys_maker, &["Hewlett"]) {
        t.name = format!("HP {sys_model}"); t.site = Some("HP".into()); t.url = "https://support.hp.com/drivers".into(); t.clip = serial.to_owned();
        t.hint = if serial.is_empty() { "Enter the serial number from the sticker on the PC, then open the BIOS section." } else { "Paste the serial number (it is on your clipboard), then open the BIOS section." }.into();
        t.search_url = search(&format!("\"{sys_model}\" BIOS site:support.hp.com")); return t;
    }
    if has(&sys_maker, &["Lenovo"]) {
        let friendly = if is_generic(&sys_version) { sys_model.clone() } else { sys_version.clone() };
        t.name = format!("Lenovo {friendly}"); t.site = Some("Lenovo".into()); t.url = "https://pcsupport.lenovo.com/".into(); t.clip = serial.to_owned();
        t.hint = if serial.is_empty() { "Enter the serial number or model, then Drivers & Software > BIOS/UEFI." } else { "Paste the serial number (it is on your clipboard), then Drivers & Software > BIOS/UEFI." }.into();
        t.search_url = search(&format!("\"{friendly}\" BIOS site:pcsupport.lenovo.com")); return t;
    }

    let (asus, msi, giga, asrock) = (has(&bb_maker, &["ASUS"]), has(&bb_maker, &["Micro-Star", "MSI"]), has(&bb_maker, &["Gigabyte", "GIGA-BYTE"]), has(&bb_maker, &["ASRock"]));
    let real_sys_model = !is_generic(&sys_model) && !sys_model.eq_ignore_ascii_case(&bb_product) && !ms_code(&sys_model);

    // ---- laptops and prebuilts from the board makers
    if (laptop || (real_sys_model && !asrock)) && (asus || msi || giga) && real_sys_model {
        if asus {
            // "ROG Strix G513QM_G513QM", "ASUS TUF Gaming F15 FX506HM_FX506HM": the support site uses the short code
            let code = if let Some(i) = sys_model.rfind('_') { sys_model[i + 1..].to_owned() } else { sys_model.rsplit(' ').next().unwrap_or("").to_owned() };
            t.name = format!("ASUS {}", sys_model.replace(&format!("_{code}"), "")); t.site = Some("ASUS".into());
            t.search_url = search(&format!("\"{code}\" BIOS site:asus.com"));
            if asus_code(&code) { t.url = format!("https://www.asus.com/supportonly/{}/helpdesk_bios/", esc(&code)); t.exact = true; } else { t.url = t.search_url.clone(); }
            t.hint = "The newest version is at the top of the BIOS & Firmware list.".into(); return t;
        }
        let site = if msi { "MSI" } else { "Gigabyte" };
        t.site = Some(site.into()); t.name = format!("{site} {sys_model}");
        t.search_url = search(&format!("\"{sys_model}\" BIOS support site:{}", if msi { "msi.com" } else { "gigabyte.com" }));
        t.url = t.search_url.clone(); t.hint = "Open the result for your exact model, then Support > BIOS.".into(); return t;
    }

    // ---- retail motherboards: the big four have predictable addresses
    let product = bb_product.clone();
    if asus && !is_generic(&product) {
        t.name = format!("ASUS {product}"); t.site = Some("ASUS".into()); t.exact = true;
        t.url = format!("https://www.asus.com/supportonly/{}/helpdesk_bios/", esc(&product));
        t.search_url = search(&format!("\"{product}\" BIOS site:asus.com"));
        t.hint = "The newest version is at the top of the list. Flash it with EZ Flash from the BIOS.".into(); return t;
    }
    if msi && !is_generic(&product) {
        // "MAG B550 TOMAHAWK (MS-7C91)"
        let mut name = product.clone();
        if name.is_ascii() { if let Some(a) = name.to_uppercase().find("(MS-") { if let Some(b) = name[a..].find(')') { name.replace_range(a..a + b + 1, ""); } } }
        let name = clean(&name);
        let shown = if name.is_empty() { product.clone() } else { name.clone() };
        t.site = Some("MSI".into()); t.name = format!("MSI {shown}");
        t.search_url = search(&format!("\"{shown}\" BIOS site:msi.com"));
        if !name.is_empty() && !name.to_uppercase().starts_with("MS-") {
            let kept: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || ". -".contains(*c)).collect();
            t.url = format!("https://www.msi.com/Motherboard/{}/support#bios", kept.split_whitespace().collect::<Vec<_>>().join("-")); t.exact = true;
        } else { t.url = t.search_url.clone(); }
        t.hint = "The newest version is at the top of the BIOS tab. Flash it with M-Flash from the BIOS.".into(); return t;
    }
    if asrock && !is_generic(&product) {
        let name = product.replace('/', "");   // "X370 Killer SLI/ac" is ".../X370 Killer SLIac/"
        t.name = format!("ASRock {product}"); t.site = Some("ASRock".into()); t.exact = true;
        t.url = format!("https://www.asrock.com/mb/{}/{}/index.asp#BIOS", if amd_cpu { "AMD" } else { "Intel" }, esc(&name));
        t.search_url = search(&format!("\"{product}\" BIOS site:asrock.com"));
        t.hint = "The newest version is at the top of the BIOS table. Flash it with Instant Flash from the BIOS.".into(); return t;
    }
    if giga && !is_generic(&product) {
        // Gigabyte addresses carry a board revision ("-rev-10") that Windows does not reliably report, so go through a search of their site
        let name = if product.is_ascii() && product.to_uppercase().ends_with("-CF") { product[..product.len() - 3].to_owned() } else { product.clone() };   // older boards report "B450M DS3H-CF"
        t.name = format!("Gigabyte {name}"); t.site = Some("Gigabyte".into());
        t.search_url = search(&format!("\"{name}\" support BIOS site:gigabyte.com/Motherboard"));
        t.url = t.search_url.clone();
        t.hint = "Open the result for your exact board and revision (printed on the board's corner), then Support > BIOS. Flash with Q-Flash.".into(); return t;
    }

    // ---- everyone else: search the maker's own site, or the open web when we don't know the maker
    let maker = if is_generic(&bb_maker) { sys_maker.clone() } else { bb_maker.clone() };
    let what = if !is_generic(&product) { product.clone() } else if !is_generic(&sys_model) { sys_model.clone() } else { String::new() };
    for (pats, site) in SITES {
        if has(&maker, pats) || has(&sys_maker, pats) {
            t.site = Some((*site).into()); t.name = clean(&format!("{maker} {what}"));
            t.search_url = search(&format!("{}BIOS update site:{site}", if what.is_empty() { String::new() } else { format!("\"{what}\" ") }));
            t.url = t.search_url.clone(); t.hint = format!("Open the result for your exact model on {site}."); return t;
        }
    }
    t.name = clean(&format!("{maker} {what}")); t.site = None;
    t.search_url = search(&format!("{}BIOS update download", if t.name.is_empty() { "motherboard ".to_owned() } else { format!("\"{}\" ", t.name) }));
    t.url = t.search_url.clone();
    t.hint = "This maker isn't one the app knows. Only download a BIOS from the manufacturer's own website, never from a driver-download site.".into();
    t
}

pub fn self_test() -> String {
    let mut fails: Vec<String> = Vec::new();
    let mut eq = |what: &str, t: &Target, url: &str, exact: bool| if t.url != url || t.exact != exact { fails.push(format!("{what}: got {} exact={}", t.url, t.exact)); };
    eq("asus", &resolve("ASUSTeK COMPUTER INC.", "TUF GAMING B650-PLUS WIFI", "ASUS", "System Product Name", "System Version", "", false, true), "https://www.asus.com/supportonly/TUF%20GAMING%20B650-PLUS%20WIFI/helpdesk_bios/", true);
    eq("msi", &resolve("Micro-Star International Co., Ltd.", "MAG B550 TOMAHAWK (MS-7C91)", "Micro-Star International Co., Ltd.", "MS-7C91", "1.0", "", false, true), "https://www.msi.com/Motherboard/MAG-B550-TOMAHAWK/support#bios", true);
    eq("asrock amd", &resolve("ASRock", "X370 Killer SLI/ac", "To Be Filled By O.E.M.", "To Be Filled By O.E.M.", "", "", false, true), "https://www.asrock.com/mb/AMD/X370%20Killer%20SLIac/index.asp#BIOS", true);
    eq("asrock intel", &resolve("ASRock", "Z790 Pro RS", "To Be Filled By O.E.M.", "To Be Filled By O.E.M.", "", "", false, false), "https://www.asrock.com/mb/Intel/Z790%20Pro%20RS/index.asp#BIOS", true);
    eq("asus laptop", &resolve("ASUSTeK COMPUTER INC.", "G513QM", "ASUSTeK COMPUTER INC.", "ROG Strix G513QM_G513QM", "1.0", "", true, true), "https://www.asus.com/supportonly/G513QM/helpdesk_bios/", true);
    eq("this pc", &resolve("ASUSTeK COMPUTER INC.", "ROG STRIX B650-A GAMING WIFI", "ASUS", "System Product Name", "System Version", "", false, true), "https://www.asus.com/supportonly/ROG%20STRIX%20B650-A%20GAMING%20WIFI/helpdesk_bios/", true);
    let g = resolve("Gigabyte Technology Co., Ltd.", "B450M DS3H-CF", "Gigabyte Technology Co., Ltd.", "B450M DS3H", "", "", false, true);
    if g.exact || !g.url.contains("gigabyte.com") || g.url.contains("-CF") { fails.push(format!("gigabyte: {}", g.url)); }
    let d = resolve("Dell Inc.", "0XYZ12", "Dell Inc.", "XPS 8940", "", "ABC1234", false, false);
    if d.url != "https://www.dell.com/support/home/" || d.clip != "ABC1234" { fails.push(format!("dell: {} {}", d.url, d.clip)); }
    let b = resolve("BIOSTAR Group", "B550MH", "BIOSTAR Group", "B550MH", "", "", false, true);
    if b.exact || !b.url.contains("biostar.com.tw") { fails.push(format!("biostar: {}", b.url)); }
    let u = resolve("Some Unknown Maker", "ZX-1000", "", "", "", "", false, false);
    if u.exact || u.site.is_some() || !u.url.starts_with("https://www.google.com/search?q=") { fails.push(format!("unknown: {}", u.url)); }
    let l = resolve("LENOVO", "LNVNB161216", "LENOVO", "82JU", "Legion 5 15ACH6H", "PF2ABCDE", true, true);
    if l.url != "https://pcsupport.lenovo.com/" || !l.name.contains("Legion 5") { fails.push(format!("lenovo: {} {}", l.url, l.name)); }
    let ml = resolve("Micro-Star International Co., Ltd.", "MS-1582", "Micro-Star International Co., Ltd.", "Katana GF66 11UE", "REV:1.0", "", true, false);
    if ml.exact || !ml.url.contains("msi.com") { fails.push(format!("msi laptop: {}", ml.url)); }
    let c = Cpu::of("13th Gen Intel(R) Core(TM) i7-13700KF"); if !(c.raptor && c.hybrid && !c.am5) { fails.push("cpu 13700KF".into()); }
    let c = Cpu::of("Intel(R) Core(TM) i5-13400F"); if c.raptor || !c.hybrid { fails.push("cpu 13400F".into()); }
    let c = Cpu::of("AMD Ryzen 7 7800X3D 8-Core Processor"); if !(c.am5 && c.ryzen7000x3d && c.x3d && c.amd) { fails.push("cpu 7800X3D".into()); }
    let c = Cpu::of("AMD Ryzen 7 9800X3D 8-Core Processor"); if !(c.am5 && !c.ryzen7000x3d && c.x3d) { fails.push("cpu 9800X3D".into()); }
    let c = Cpu::of("AMD Ryzen 5 5600X 6-Core Processor"); if c.am5 || c.x3d { fails.push("cpu 5600X".into()); }
    let c = Cpu::of("Intel(R) Core(TM) Ultra 7 265K"); if !(c.ultra200k && c.hybrid && !c.raptor) { fails.push("cpu 265K".into()); }
    if date_words("2025-04-02") != "2 Apr 2025" || !date_words("soon").is_empty() { fails.push("date".into()); }
    if fails.is_empty() { "bios links and CPU rules: 19 of 19 ok".into() } else { format!("bios links FAILED: {}", fails.join("; ")) }
}

// ---------------------------------------------------------------- which CPU this is, for the tips

#[derive(Default, Debug)]
pub struct Cpu { pub amd: bool, pub intel: bool, pub raptor: bool, pub x3d: bool, pub am5: bool, pub ryzen7000x3d: bool, pub ultra200k: bool, pub hybrid: bool }

/// After `marker` in the name: the run of digits, and what follows them up to the next space.
fn number_after<'a>(name: &'a str, marker: &str) -> Option<(u32, usize, &'a str)> {
    let at = name.find(marker)? + marker.len();
    let rest = &name[at..];
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 { return None; }
    let tail = rest[digits..].split(' ').next().unwrap_or("");
    Some((rest[..digits].parse().ok()?, digits, tail))
}

impl Cpu {
    pub fn of(name: &str) -> Cpu {
        let l = name.to_lowercase();
        let mut c = Cpu { amd: l.contains("amd") || l.contains("ryzen"), intel: l.contains("intel"), x3d: l.contains("x3d"), ..Default::default() };
        // Core i5 / i7 / i9: "i7-13700KF"
        for tier in [5u8, 7, 9] {
            if let Some((model, digits, tail)) = number_after(name, &format!("i{tier}-")) {
                if digits != 5 { continue; }
                let gen = model / 1000;
                if (12..=14).contains(&gen) { c.hybrid = true; }
                if c.intel && (gen == 13 || gen == 14) && (tail.starts_with('K') || (tier != 5 && tail.is_empty())) { c.raptor = true; }
            }
        }
        // Core Ultra 200S: "Ultra 7 265K"
        for tier in ['5', '7', '9'] {
            if let Some((model, digits, tail)) = number_after(name, &format!("Ultra {tier} ")) {
                if digits == 3 && model / 100 == 2 { c.hybrid = true; if c.intel && tail.starts_with('K') { c.ultra200k = true; } }
            }
        }
        if !c.intel { c.hybrid = false; }
        // Ryzen: "Ryzen 7 7800X3D"
        for tier in ['3', '5', '7', '9'] {
            if let Some((model, digits, tail)) = number_after(name, &format!("Ryzen {tier} ")) {
                if digits != 4 { continue; }
                if (7..=9).contains(&(model / 1000)) { c.am5 = true; }
                if model / 1000 == 7 && tail.starts_with("X3D") { c.ryzen7000x3d = true; }
            }
        }
        c
    }
}

/// "2025-04-02" -> "2 Apr 2025"; anything else -> "".
pub fn date_words(iso: &str) -> String {
    let p: Vec<u32> = iso.get(..10).unwrap_or("").split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 || !(1..=12).contains(&p[1]) || !(1..=31).contains(&p[2]) { return String::new(); }
    format!("{} {} {}", p[2], ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][p[1] as usize - 1], p[0])
}

const ALL: &str = "FOR EVERY PC";
const AMD: &str = "AMD ONLY  \u{b7}  shown because this PC has a Ryzen";
const INTEL: &str = "INTEL ONLY  \u{b7}  shown because this PC has an Intel CPU";

pub struct Tip { pub title: String, pub body: String, pub group: &'static str }

fn tip_card(ui: &mut Ui, title: &str, body: &str) {
    let p = ui.painter().clone();
    let width = ui.available_width();
    let tg = p.layout(title.to_owned(), semi(13.5), TEXT, width - 36.0);
    let bg = p.layout(body.to_owned(), ui_font(12.0), MUTED, (width - 36.0).min(1000.0));
    let h = 14.0 + tg.size().y + 5.0 + bg.size().y + 14.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    if ui.is_rect_visible(rect) {
        p.rect_filled(rect, 10.0, CARD);
        p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        p.galley(Pos2::new(rect.left() + 18.0, rect.top() + 14.0), tg.clone(), TEXT);
        p.galley(Pos2::new(rect.left() + 18.0, rect.top() + 14.0 + tg.size().y + 5.0), bg, MUTED);
    }
    ui.add_space(4.0);
}

impl App {
    fn bios_target(&self) -> Target {
        let c = Cpu::of(&self.cpu);
        resolve(self.hw_text("bbmaker"), self.hw_text("bbproduct"), self.hw_text("sysmaker"), self.hw_text("sysmodel"), self.hw_text("sysversion"), self.hw_text("serial"), self.hw_is("islaptop"), c.amd)
    }

    /// Where a setting lives on this board's BIOS. Menu names move between BIOS versions, so these are "usually".
    fn bios_where(&self, asus: &str, msi: &str, gigabyte: &str, asrock: &str) -> String {
        match self.hw_text("boardvendor") {
            "asus" => format!("On ASUS it is usually under {asus}."),
            "msi" => format!("On MSI it is usually under {msi}."),
            "gigabyte" => format!("On Gigabyte it is usually under {gigabyte}."),
            "asrock" => format!("On ASRock it is usually under {asrock}."),
            "oem" => "Prebuilt PCs (Dell, HP, Lenovo and the like) often hide or lock this; if the option isn't there, it can't be changed.".into(),
            _ => format!("Usually: ASUS {asus}  |  MSI {msi}  |  Gigabyte {gigabyte}  |  ASRock {asrock}."),
        }
    }

    pub fn bios_tips(&self) -> (Vec<Tip>, Vec<String>) {
        let c = Cpu::of(&self.cpu);
        let steer = self.steer_cpu();
        let laptop = self.hw_is("islaptop");
        let am5 = c.amd && !laptop && c.am5;
        let profile = if c.amd { "EXPO (or DOCP / XMP on older boards)" } else { "XMP" };
        let legacy = self.hw_text("firmware") == "legacy";
        let mut items: Vec<Tip> = Vec::new();
        let mut add = |title: String, body: String, group: &'static str| items.push(Tip { title, body, group });

        // ------------------------------------------------ every PC
        add(format!("Memory profile: {profile}{}", if self.hw_is("xmp") { "  (already on, by the look of it)" } else { "" }),
            format!("Set: load profile 1. {} Why: RAM runs at a slow safe default until you do; on most gaming PCs this is the biggest free FPS gain there is. If the PC fails to start afterwards the board retries and falls back by itself; worst case, clear CMOS and you are back to defaults.",
                self.bios_where("Ai Tweaker (or Extreme Tweaker) > Ai Overclock Tuner", &format!("OC > {}, also the button on the EZ Mode front page", if c.amd { "A-XMP / EXPO" } else { "XMP" }), "Tweaker > Extreme Memory Profile (X.M.P. / EXPO)", "OC Tweaker > DRAM Profile Configuration > Load XMP / EXPO Setting")), ALL);
        let why_update = if c.raptor { "For this CPU it matters: Intel's fix for the 13th/14th-gen instability only arrives through a BIOS update. " }
            else if c.amd && c.ryzen7000x3d { "On a Ryzen 7000X3D it is a safety fix too: early AM5 BIOSes could push a memory-related voltage too high with EXPO on, and AMD capped it in 2023. " }
            else if c.x3d { "For X3D chips the newer AGESA versions carry scheduling and stability fixes. " }
            else if c.ultra200k { "Core Ultra 200S chips gained real performance from BIOS updates after launch, and 200S Boost needs a recent one. " }
            else { "Newer versions bring memory compatibility and CPU fixes. " };
        add("BIOS update, from the board maker's own page".into(),
            format!("Press Get the latest BIOS at the top: it opens the maker's download page for this board. Flash the file with the board's built-in tool (ASUS EZ Flash, MSI M-Flash, Gigabyte Q-Flash, ASRock Instant Flash) from a USB stick. {why_update}Before you flash: if the Windows drive is BitLocker-encrypted, suspend BitLocker first or you will be asked for the recovery key. After you flash: every setting is back to default, so redo this list. Never switch off mid-flash."), ALL);
        add(format!("Resizable BAR and Above 4G Decoding: on{}", if self.hw_text("rebar") == "1" { "  (already on, by the look of it)" } else { "" }),
            format!("Set: both Enabled. {} Why: lets the CPU address all of the graphics card's memory at once. Worth a few percent in some games, nothing in others, never a loss worth worrying about. {}",
                self.bios_where("Advanced > PCI Subsystem Settings (there is also a ReSize BAR button at the top of Advanced Mode)", "Settings > Advanced > PCIe/PCI Sub-system Settings", "Settings > IO Ports", "Advanced > PCI Configuration (ASRock calls it C.A.M.)"),
                if legacy { "Not available on this PC until Windows is on UEFI (see Firmware mode above)." } else { "Needs UEFI mode, which this PC already uses." }), ALL);

        // ------------------------------------------------ AMD
        if c.amd && steer {
            add("CPPC Dynamic Preferred Cores: Auto or Driver".into(), "Set: Auto (same as Driver). Usually under Advanced > AMD CBS > SMU Common Options on every brand. Why: on a two-CCD Ryzen the chipset driver decides per game which half of the CPU to use, and the steering this app sets up on the CPU tab relies on it. Cache or Frequency forces one answer for everything and breaks that. While there: CPPC and CPPC Preferred Cores should be Enabled or Auto.".into(), AMD);
            add("Global C-state Control: Enabled, not Auto".into(), "Set: Enabled. Usually under Advanced > AMD CBS, sometimes one level down in CPU Common Options. Why: on some boards Auto means Disabled on X3D chips, and without C-states Windows cannot park the second CCD, so games can land on the wrong cores. Owners report this fixes steering that won't engage. Nobody has published a measured FPS figure, so treat it as a fix for a problem, not a boost.".into(), AMD);
        }
        if am5 {
            add("Memory Context Restore: Enabled  (start-up time, not FPS)".into(),
                format!("Set: Memory Context Restore Enabled, and Power Down Enable Enabled with it; the two belong together. {} Why: AM5 boards re-test the memory on every cold start, which is the half minute of black screen before the logo. This reuses the last result and brings start-up down to a few seconds. It locks in whatever the memory was trained to, so only use it once the memory profile is stable; if the PC then fails to start or throws memory errors, switch it back off.",
                    self.bios_where("Ai Tweaker (or Extreme Tweaker) > DRAM Timing Control", "OC > Advanced DRAM Configuration", "Tweaker > Advanced Memory Settings", "Advanced > AMD CBS > UMC Common Options > DDR Options > DDR Memory Features")), AMD);
        }
        if c.amd && !steer && !laptop {
            add("Optional: Global C-state Control off".into(), "Set: Disabled, if you want to try it. Usually under Advanced > AMD CBS. Effect: cores stop dropping into sleep states, so there is no wake-up delay when a game thread needs one. Some players measure better 1% lows in high-FPS shooters this way. What it costs: more power and heat at idle, and possibly a little peak single-core boost. This chip has one CCD, so there is no core parking to break. Test it in your own game and keep whichever is better; Auto is never wrong.".into(), AMD);
        }
        if c.amd && !laptop {
            add("Optional: Precision Boost Overdrive with a negative Curve Optimizer".into(),
                format!("Set: PBO Enabled (or Advanced), Curve Optimizer All Cores, Negative, starting at 10; go further in steps of 5 only while it stays stable. {} Why: it is an undervolt, so the CPU runs cooler and boosts a little higher, worth a few percent. The catch is stability: too far and you get crashes weeks later. The Stability row on the PC check tab (WHEA errors) is your early warning, and the Core check in the Lab screens each core. Skip this one if you don't want to test.",
                    self.bios_where("Ai Tweaker > Precision Boost Overdrive, or Advanced > AMD Overclocking", "OC > Advanced CPU Configuration > AMD Overclocking", "Tweaker > Advanced CPU Settings > Precision Boost Overdrive", "Advanced > AMD Overclocking")), AMD);
        }

        // ------------------------------------------------ Intel
        if c.raptor {
            add("Intel Default Settings profile".into(),
                format!("Set: the power profile called Intel Default Settings (Performance). {} Why: Intel's own instruction for 13th and 14th-gen chips. The board makers' unlimited power profiles are part of what wore these CPUs out; the loss in games is close to nothing.",
                    self.bios_where("Ai Tweaker > Performance Preferences", "OC > CPU Cooler Tuning (pick Intel Default Settings)", "Tweaker > Intel Default Settings", "OC Tweaker > CPU Configuration > Intel Default Settings")), INTEL);
        }
        if c.hybrid && !laptop {
            add("Intel Application Optimization: switch on Dynamic Tuning (DTT)".into(), "Set: Intel Dynamic Tuning Technology: Enabled (newer BIOSes may call it Innovation Platform Framework). Its menu differs per board, so use the BIOS's own search for \"Dynamic Tuning\". Then, back in Windows, install the Intel DTT driver from the board's support page; the Intel Application Optimization app from the Microsoft Store is optional and shows which games are covered. Why: APO is Intel's per-game thread scheduling for CPUs with P and E cores. It only does anything in the games on Intel's list, and on 12th and 13th-gen chips support is limited to an Advanced Mode. It costs nothing in the games it doesn't cover.".into(), INTEL);
        }
        if c.intel && !laptop {
            add("Optional: CPU C-states off".into(), "Set: CPU C-states (or Package C State Limit) Disabled, if you want to try it. Effect: cores stop dropping into sleep states, so there is no wake-up delay when a game thread needs one; some players measure better 1% lows in high-FPS shooters. What it costs: more power and heat at idle, and on Intel the highest turbo speeds rely on idle cores being asleep, so check your clock speeds in-game afterwards. Keep whichever tests better; Auto is never wrong.".into(), INTEL);
        }
        if c.ultra200k {
            add("Optional: Intel 200S Boost profile".into(), "Set: the profile named Intel 200S Boost, in the overclocking menu of a Z890 board on a recent BIOS. Why: Intel's own overclocking profile for K-series Core Ultra 200S chips. It raises the chip's internal bus speeds and allows XMP memory up to DDR5-8000, and Intel keeps the CPU warranty with it. Nearly all of the gain comes from the fast memory: with an ordinary kit it does very little, so skip it unless you have a DDR5-7200 or faster XMP kit. Stability still isn't guaranteed; if anything misbehaves, switch it off.".into(), INTEL);
        }

        let mut leave: Vec<String> = Vec::new();
        leave.push("Secure Boot, TPM (fTPM / PTT), IOMMU and SVM / VT-x.  Vanguard checks these. This app never touches them, and no tweak guide that tells you to switch them off is worth following.".into());
        leave.push("CSM.  Keep it off (UEFI). Never turn it on to \"fix\" something.".into());
        if steer { leave.push("C-states (Global C-state Control).  Leave on Auto or Enabled, never Disabled, on this CPU. Two-CCD core parking depends on them: switch them off and games can land on the wrong half of the chip.".into()); }
        leave.push("SMT / Hyper-Threading.  Leave on.".into());
        if c.amd { leave.push("X3D Turbo Mode, Turbo Game Mode, X3D Gaming Mode.  They switch off SMT and, on 12 and 16-core chips, the whole second CCD. Independent tests found the gain is small to none and everything else gets slower. Leave off unless you measure a win in your own game.".into()); }
        if c.hybrid { leave.push("E-cores.  Leave them on. Windows 11 already keeps games on the P-cores; switching the E-cores off removes the cores that soak up Discord, the browser and capture software.".into()); }
        if c.intel { leave.push("Intel VMD / RST storage mode.  Never flip it on an installed Windows: it won't start afterwards, and Vanguard has rejected some of those storage drivers.".into()); }
        leave.push("Spread Spectrum, HPET switches, manual voltages and load-line settings.  Nothing here for frame times, and the voltage ones can do real damage.".into());
        (items, leave)
    }

    fn bios_board_line(&self) -> String {
        let b = self.hw_text("board");
        if b.is_empty() || b == "unknown" { return String::new(); }
        let ver = self.hw_text("biosver");
        let d = date_words(self.hw_text("biosdate"));
        format!("{b}{}", if ver.is_empty() { String::new() } else { format!("   \u{b7}   BIOS {ver}{}", if d.is_empty() { String::new() } else { format!("  ({d})") }) })
    }

    pub fn bios_list_text(&self) -> String {
        let (tips, leave) = self.bios_tips();
        let board = self.bios_board_line();
        let mut s = format!("BIOS list for {}  /  {}\r\nFrom {APP_NAME} {VERSION}\r\n\r\n", if board.is_empty() { "this PC" } else { board.as_str() }, self.cpu);
        let flagged: Vec<&(String, String, String)> = self.bios_rows.iter().filter(|r| r.0 == "FAIL" || r.0 == "WARN").collect();
        if !flagged.is_empty() {
            s.push_str("FLAGGED ON THIS PC\r\n");
            for r in flagged { s.push_str(&format!("- {}: {}\r\n", r.1, r.2)); }
            s.push_str("\r\n");
        }
        s.push_str("SUGGESTED SETTINGS (set them yourself in the BIOS)\r\n");
        let mut group = "";
        for (n, t) in tips.iter().enumerate() {
            if t.group != group { group = t.group; s.push_str(&format!("-- {} --\r\n", group.split('\u{b7}').next().unwrap_or(group).trim())); }
            s.push_str(&format!("{}. {}\r\n   {}\r\n\r\n", n + 1, t.title, t.body));
        }
        s.push_str("LEAVE THESE ALONE\r\n");
        for l in &leave { s.push_str(&format!("- {l}\r\n")); }
        s.push_str("\r\nSave and exit is usually F10. If the PC won't start after a change, clear CMOS (button or jumper on the board, or pull the coin battery for a minute) and everything is back to defaults.\r\n");
        s
    }

    /// Opens the maker's own BIOS download page for this board (or, with `search`, a search limited to the maker's site).
    /// The app downloads nothing and flashes nothing: it gets you to the right page and tells you what you have now.
    fn open_bios_page(&mut self, ctx: &egui::Context, search: bool) {
        if self.hw_text("bbmaker").is_empty() && self.hw_text("sysmaker").is_empty() { self.status = "The board hasn't been read yet. Press Read again first.".into(); return; }
        let t = self.bios_target();
        let url = if search { t.search_url.clone() } else { t.url.clone() };
        let clipped = !search && !t.clip.is_empty();
        if clipped { ctx.copy_text(t.clip.clone()); }
        if !native::open_url(&url) { self.push(&format!("BIOS page: {url}"), LOG_TEXT); self.status = "Could not open the browser. The address is in the output log (Show, then Copy).".into(); return; }
        let mut place = if search || !t.exact { match &t.site { Some(s) => format!("Opened a search of {s}'s own site for {}.", t.name), None => format!("Opened a web search for {}.", t.name) } } else { format!("Opened {}'s BIOS page for {}.", t.site.clone().unwrap_or_default(), t.name) };
        if !search && t.site.is_some() && !t.exact && t.url != t.search_url { place = format!("Opened {} support for {}.", t.site.clone().unwrap_or_default(), t.name); }
        let have = self.hw_text("biosver").to_owned();
        let when = date_words(self.hw_text("biosdate"));
        self.status = format!("{place}{}  {}", if have.is_empty() { String::new() } else { format!("  You have {have}{}.", if when.is_empty() { String::new() } else { format!(" from {when}") }) }, if clipped || t.clip.is_empty() { t.hint.clone() } else { t.hint.replace(" (it is on your clipboard)", "") });
    }

    pub fn bios_read(&mut self, ctx: &egui::Context) {
        if self.busy() { self.status = "Busy: wait for the current run to finish.".into(); return; }
        self.bios_rows.clear();
        self.bios_ran = true;
        self.run_engine(ctx, "BIOS read-out", "-BiosInfo", false, true);
    }

    pub fn bios_finished(&mut self) {
        let rank = |s: &str| match s { "FAIL" => 0, "WARN" => 1, "INFO" => 2, _ => 3 };
        self.bios_rows.sort_by_key(|r| rank(&r.0));   // stable: the engine's order is kept inside each rank
        let look = self.bios_rows.iter().filter(|r| rank(&r.0) <= 1).count();
        self.status = format!("BIOS read-out finished: {} Nothing was changed.", if look == 0 { "nothing flagged.".to_owned() } else { format!("{look} thing{} flagged, listed first.", if look == 1 { "" } else { "s" }) });
    }

    pub fn bios_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.bios_ran && !self.busy() && !self.intro { self.bios_read(&ctx); }
        self.page_scroll(ui, "bios", |app, ui| {
            ui.add(egui::Label::new(RichText::new("BIOS settings can't be changed from inside Windows on a normal motherboard: there is no supported way, and the unofficial tools write raw firmware memory and can leave a PC that won't start. This page reads what Windows can see, lists what to set for this CPU and board and where to find it, and can restart straight into the BIOS. You can't see this window while you're in there, so save or copy the list to your phone first.").font(ui_font(12.5)).color(MUTED)).wrap());
            ui.add_space(10.0);
            let board = app.bios_board_line();
            if !board.is_empty() { ui.label(RichText::new(board).font(semi(13.5)).color(ACCENT_TEXT)); ui.add_space(8.0); }
            let free = !app.busy();
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, "Get the latest BIOS", Btn::Primary, true, 170.0).clicked() { app.open_bios_page(&ctx, false); }
                if theme::button(ui, "Restart into BIOS", Btn::Plain, free, 0.0).clicked() {
                    app.dialog = Some(Dialog::Confirm { title: "Restart into BIOS".into(), text: "Restart now and open the BIOS setup?\n\nSave your work first: Windows restarts 5 seconds after you press Restart. Got the list on your phone? You won't see this window in there.\n\nThis is the same request as Settings > System > Recovery > Advanced startup > UEFI Firmware Settings. It changes no setting by itself.".into(),
                        yes: "Restart".into(), no: "Cancel".into(), danger: true, then: Pending::Engine("Restart into BIOS".into(), "-RebootFirmware".into()) });
                }
                if theme::button(ui, "Read again", Btn::Plain, free, 0.0).clicked() { app.bios_read(&ctx); }
                if theme::button(ui, "Save my list...", Btn::Plain, true, 0.0).clicked() {
                    if let Some(path) = native::save_file(app.hwnd, "Save the BIOS list", "Text file (*.txt)", "*.txt", "BIOS list.txt") {
                        app.status = match std::fs::write(&path, app.bios_list_text()) { Ok(()) => format!("BIOS list saved to {path}"), Err(e) => format!("Could not write the file: {e}") };
                    }
                }
                if theme::button(ui, "Copy my list", Btn::Plain, true, 0.0).clicked() { ctx.copy_text(app.bios_list_text()); app.status = "BIOS list copied. Paste it into a message to yourself so it's on your phone.".into(); }
            });
            ui.add_space(6.0);
            if !app.hw_text("bbmaker").is_empty() || !app.hw_text("sysmaker").is_empty() {
                let t = app.bios_target();
                let note = if t.exact { format!("Goes to {}'s BIOS page for {}.", t.site.clone().unwrap_or_default(), t.name) }
                    else if let Some(s) = &t.site { if t.url != t.search_url { format!("Goes to {s} support for {}.", t.name) } else { format!("Goes to a search of {s}'s own site for {}.", t.name) } }
                    else { format!("Unknown maker: goes to a web search for {}.", t.name) };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(note).font(ui_font(11.5)).color(FAINT));
                    if t.url != t.search_url && theme::link(ui, "Wrong page? Search the maker's site for this board instead").clicked() { app.open_bios_page(&ctx, true); }
                });
            }
            ui.add_space(12.0);
            ui.label(RichText::new("READ FROM THIS PC  \u{b7}  nothing is changed").font(semi(10.0)).color(FAINT));
            ui.add_space(4.0);
            if app.bios_rows.is_empty() { ui.label(RichText::new(if app.busy() && app.mode == "BIOS read-out" { "Reading..." } else { "Not read yet." }).font(ui_font(12.5)).color(FAINT)); }
            let mut latest = false;
            for (i, (state, name, detail)) in app.bios_rows.clone().iter().enumerate() {
                if state_row(ui, Id::new(("bios", i)), state, name, detail, if name == "BIOS version" { Some("Get the latest") } else { None }) { latest = true; }
                ui.add_space(6.0);
            }
            if latest { app.open_bios_page(&ctx, false); }
            ui.add_space(12.0);
            ui.label(RichText::new("SUGGESTED FOR THIS PC  \u{b7}  set these yourself in the BIOS. Nothing on this page changes them").font(semi(10.0)).color(FAINT));
            let (tips, leave) = app.bios_tips();
            let mut group = "";
            for t in &tips {
                if t.group != group { group = t.group; ui.add_space(8.0); ui.label(RichText::new(group).font(semi(10.0)).color(if group == ALL { FAINT } else { ACCENT_TEXT })); ui.add_space(2.0); }
                tip_card(ui, &t.title, &t.body);
            }
            ui.add_space(12.0);
            ui.label(RichText::new("LEAVE THESE ALONE").font(semi(10.0)).color(FAINT));
            ui.add_space(4.0);
            for l in &leave {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 0.0), Sense::hover());
                let g = ui.painter().layout(l.clone(), ui_font(12.0), MUTED, (rect.width() - 20.0).min(1000.0));
                let (r, _) = ui.allocate_exact_size(Vec2::new(rect.width(), g.size().y + 8.0), Sense::hover());
                ui.painter().circle_filled(Pos2::new(r.left() + 6.0, r.top() + 9.0), 2.0, FAINT);
                ui.painter().galley(Pos2::new(r.left() + 18.0, r.top()), g, MUTED);
            }
            let _ = Rect::NOTHING;
        });
    }
}
