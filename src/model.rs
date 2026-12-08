//! Study data, solver (instantaneous centre of rotation), comparison and .cin files.
//! Rules come from app/MECHANICS.md (decompiled behaviour of the original).

use egui::Color32;

pub const MAX_PT: usize = 10;
pub const MAX_TC: usize = 100;
pub const PICK: i32 = 4;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
impl P {
    pub fn new(x: i32, y: i32) -> Self {
        P { x, y }
    }
    pub fn hit(&self, m: P) -> bool {
        m.x < self.x + PICK && m.x > self.x - PICK && m.y < self.y + PICK && m.y > self.y - PICK
    }
}

/// A data point of the "bilan des vitesses" (original MemoTrace).
#[derive(Clone, Default, Debug)]
pub struct Data {
    pub coords: P,
    pub pt2: P,
    pub pt1bis: P,
    pub pt2bis: P,
    pub pt_ext: P,
    pub check_pt: bool,
    pub check_move: bool,
    pub dir: bool,
    pub sens: bool,
    pub intensite_c: bool,
    pub intensite: f32,
    pub centre: bool,
    pub comment: String,
}

/// A construction item (original MemoComple): 1 point, 2 line, 3 circle, 4 vector.
#[derive(Clone, Debug)]
pub struct Item {
    pub kind: i32,
    pub coords: P,
    pub pt2: P,
    pub pt1bis: P,
    pub pt2bis: P,
    pub pt_ext: P,
    pub sens: bool,
    pub intensite: f32,
    pub check_pt: bool,
    pub check_move: bool,
    pub color: Color32,
}
impl Default for Item {
    fn default() -> Self {
        Item {
            kind: 0,
            coords: P::default(),
            pt2: P::default(),
            pt1bis: P::default(),
            pt2bis: P::default(),
            pt_ext: P::default(),
            sens: false,
            intensite: 0.0,
            check_pt: false,
            check_move: false,
            color: Color32::BLACK,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Res {
    pub connu: bool,
    pub index: usize,
}

#[derive(Clone)]
pub struct Study {
    pub image: String,
    pub data: Vec<Data>,   // index 0 unused (holds image in the file), 1..=n
    pub items: Vec<Item>,  // index 0 unused, 1..=n
    pub results: Vec<Res>, // 0..=10
    pub n_pt: usize,
    pub n_tc: usize,
    pub echelle: i32, // TrackBar1 value (T)
    pub hscroll: i32,
    pub vscroll: i32,
    pub zoom: i32,
}

impl Default for Study {
    fn default() -> Self {
        Study {
            image: String::new(),
            data: vec![Data::default(); MAX_PT + 2],
            items: vec![Item::default(); MAX_TC + 3],
            results: vec![Res::default(); MAX_PT + 2],
            n_pt: 0,
            n_tc: 0,
            echelle: 10000,
            hscroll: 500,
            vscroll: 500,
            zoom: 0,
        }
    }
}

/// Pixels per m/s for a scale value T: T^1.5 / 3000.
pub fn px_per_ms(t: i32) -> f64 {
    (t as f64).powf(1.5) / 3000.0
}

/// Scale slider (0..45) to T: round(10^(v/10)).
pub fn slider_to_t(v: i32) -> i32 {
    10f64.powf(v as f64 / 10.0).round() as i32
}

pub fn t_to_slider(t: i32) -> i32 {
    if t <= 0 {
        return 0;
    }
    ((t as f64).log10() * 10.0).round().clamp(0.0, 45.0) as i32
}

/// Number formatting like the French Windows original ("1,5").
pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return if v.is_nan() { "NaN".into() } else if v > 0.0 { "+Infini".into() } else { "-Infini".into() };
    }
    let mut s = format!("{:.*}", 13usize.saturating_sub(v.abs().max(1.0).log10() as usize), v);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    s.replace('.', ",")
}

pub fn fmt_f32(v: f32) -> String {
    // single precision shown with ~7 significant digits like .NET Single.ToString()
    let d = v as f64;
    if d == 0.0 {
        return "0".into();
    }
    let digits = (7 - (d.abs().log10().floor() as i32 + 1)).clamp(0, 10) as usize;
    let mut s = format!("{:.*}", digits, d);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s.replace('.', ",")
}

pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".");
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok()
}

/// Tip of a velocity/vector arrow: origin + unit(pt2-origin) * sign * v * k.
pub fn arrow_tip(origin: P, dirpt: P, sign: f64, v: f64, k: f64) -> Option<(f64, f64)> {
    let dx = (dirpt.x - origin.x) as f64;
    let dy = (dirpt.y - origin.y) as f64;
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-11 {
        return None;
    }
    Some((origin.x as f64 + sign * dx / l * v * k, origin.y as f64 + sign * dy / l * v * k))
}

pub const NON_RESOLUBLE: &str = " Système non résoluble.";
pub const RESOLUBLE: &str = " Système résoluble.";

/// Locate the instantaneous centre of rotation. Returns (count, cx, cy, translation, v_known).
fn find_cir(s: &Study) -> Result<(f64, f64, bool, f64), ()> {
    let mut count = 0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    let mut known = 0;
    for i in 1..=s.n_pt {
        let d = &s.data[i];
        if d.centre {
            count += 1;
            cx = d.coords.x as f64;
            cy = d.coords.y as f64;
        }
        if d.intensite_c {
            known += 1;
        }
    }
    if known > 1 {
        return Err(());
    }
    // perpendicular lines to the known velocity and to the known direction
    let (mut a1, mut b1, mut a2, mut b2) = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
    let mut lines = 0;
    for i in 1..=s.n_pt {
        let d = &s.data[i];
        let perp = (
            (d.coords.x as f64, d.coords.y as f64),
            (
                (d.pt2.y - d.coords.y + d.coords.x) as f64,
                (d.coords.x - d.pt2.x + d.coords.y) as f64,
            ),
        );
        if d.intensite_c {
            a1 = perp.0;
            b1 = perp.1;
            lines += 1;
        }
        if !d.intensite_c && d.dir {
            a2 = perp.0;
            b2 = perp.1;
            lines += 1;
        }
    }
    if lines == 2 {
        count += 1;
        // intersection of the two perpendiculars (the original used slopes, which fails for
        // vertical perpendiculars; the same point is computed here with a determinant)
        let d1 = (b1.0 - a1.0, b1.1 - a1.1);
        let d2 = (b2.0 - a2.0, b2.1 - a2.1);
        let den = d1.0 * d2.1 - d1.1 * d2.0;
        if den.abs() > 1e-12 {
            let t = ((a2.0 - a1.0) * d2.1 - (a2.1 - a1.1) * d2.0) / den;
            cx = a1.0 + t * d1.0;
            cy = a1.1 + t * d1.1;
        }
        if den.abs() <= 1e-12 {
            // parallel perpendiculars: translation
            let mut v = 0.0;
            for i in 1..=s.n_pt {
                let d = &s.data[i];
                if d.dir && d.intensite_c {
                    v = d.intensite as f64;
                }
            }
            return Ok((cx, cy, true, v));
        }
    }
    if count != 1 {
        return Err(());
    }
    Ok((cx, cy, false, 0.0))
}

/// "3- Analyser le bilan" (AnalyserLeBilan 0x060000fc).
pub fn analyse_bilan(s: &Study) -> String {
    match find_cir(s) {
        Ok(_) => RESOLUBLE.into(),
        Err(_) => NON_RESOLUBLE.into(),
    }
}

/// Theoretical speeds (ModuleTheo) of every unknown point; None if not solvable.
pub fn theoretical(s: &Study) -> Option<Vec<Option<f64>>> {
    let (cx, cy, translation, vt) = find_cir(s).ok()?;
    let mut out = vec![None; MAX_PT + 2];
    if translation {
        for i in 1..=s.n_pt {
            if !s.results[i].connu && !s.data[i].centre {
                out[i] = Some(vt);
            }
        }
        return Some(out);
    }
    let mut r = 0.0;
    let mut v = 0.0;
    for i in 1..=s.n_pt {
        let d = &s.data[i];
        if d.dir && d.intensite_c {
            r = ((d.coords.x as f64 - cx).powi(2) + (d.coords.y as f64 - cy).powi(2)).sqrt();
            v = d.intensite as f64;
        }
    }
    let w = v / r;
    for i in 1..=s.n_pt {
        if !s.results[i].connu && !s.data[i].centre {
            let d = &s.data[i];
            out[i] = Some(w * ((d.coords.x as f64 - cx).powi(2) + (d.coords.y as f64 - cy).powi(2)).sqrt());
        }
    }
    Some(out)
}

fn associated(s: &Study, i: usize) -> f64 {
    let idx = s.results[i].index;
    if idx <= MAX_TC {
        s.items[idx].intensite as f64
    } else {
        0.0
    }
}

/// CorrectionAuto 0x060000e1. student=true gives the summed relative error.
pub fn correction(s: &Study, student: bool) -> String {
    let theo = match theoretical(s) {
        Some(t) => t,
        None => return NON_RESOLUBLE.into(),
    };
    if student {
        let mut sum = 0.0;
        for i in 1..=s.n_pt {
            if let Some(t) = theo[i] {
                sum += ((t - associated(s, i)) / t).abs() * 100.0;
            }
        }
        return format!("     Erreur relative : {} %", fmt_num((sum * 100.0).trunc() / 100.0));
    }
    let mut txt = String::new();
    for i in 1..=s.n_pt {
        if let Some(t) = theo[i] {
            let e = ((t - associated(s, i)) / t).abs() * 100.0;
            txt.push_str(&format!("\nVitesse {} = {} m.s-1 soit {} % d'erreur", i, fmt_num(t), fmt_num(e)));
        }
    }
    txt
}

/// comparaison 0x060000df: student study vs stored correction.
pub fn compare(s: &Study, c: &Study) -> String {
    let mut rapport = String::from("Rapport :\n");
    let mut v4: i64 = 0;
    if c.n_pt > s.n_pt {
        return format!("Il y a {} point(s) manquant(s).", c.n_pt - s.n_pt);
    }
    if c.n_pt < s.n_pt {
        return format!("Il y a {} point(s) en trop.", s.n_pt - c.n_pt);
    }
    let mut map = vec![0usize; MAX_PT + 2];
    let mut v3: i64 = 0;
    for k in 1..=c.n_pt {
        for j in 1..=s.n_pt {
            let a = s.data[j].coords;
            let b = c.data[k].coords;
            if a.x < b.x + 6 && a.x > b.x - 6 && a.y < b.y + 6 && a.y > b.y - 6 {
                map[k] = j;
                v3 += 1;
            }
        }
    }
    if c.n_pt as i64 - v4 > v3 {
        rapport.push_str(&format!("\n{} point(s) mal(s) placé(s).", c.n_pt as i64 - v4 - v3));
    }
    v4 = 0;
    for k in 1..=c.n_pt {
        let sd = &s.data[map[k]];
        if c.data[k].intensite_c != sd.intensite_c || c.data[k].dir != sd.dir {
            v4 += 1;
        }
    }
    if v4 > 0 {
        rapport.push_str(&format!("\n{} point(s) mal(s) défini(s).", v4));
    }
    let ratio = |k: usize| -> f64 {
        let sr = s.results[map[k]];
        let cr = c.results[k];
        if !cr.connu {
            c.items[cr.index.min(MAX_TC)].intensite as f64 / s.items[sr.index.min(MAX_TC)].intensite as f64
        } else {
            c.data[cr.index.min(MAX_PT)].intensite as f64 / s.data[sr.index.min(MAX_PT)].intensite as f64
        }
    };
    let mut g10 = 0i64;
    let mut g20 = 0i64;
    for k in 1..=c.n_pt {
        let r = ratio(k);
        if r > 0.9 && r < 1.1 {
            g10 += 1;
        }
        if r > 0.8 && r < 1.2 {
            g20 += 1;
        }
    }
    rapport.push_str(&format!("\n{} vitesse(s) bonne(s) à 10% d'erreur.", g10));
    let g20only = g20 - g10;
    rapport.push_str(&format!("\n{} vitesse(s) bonne(s) à 20% d'erreur.", g20only));
    rapport.push_str(&format!(
        "\n{} vitesse(s) totalement erronnée(s).",
        c.n_pt as i64 - g20only - g10
    ));
    rapport.push_str("\nLe bilan cinématique du document analysé devait donner comme résultats :\n");
    rapport.push_str(&correction(s, false));
    rapport
}

// ---------------------------------------------------------------- files

fn b(v: bool) -> &'static str {
    if v {
        "True"
    } else {
        "False"
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn color_name(c: Color32) -> String {
    match (c.r(), c.g(), c.b()) {
        (0, 0, 0) => "Black".into(),
        (255, 0, 0) => "Red".into(),
        (0, 0, 255) => "Blue".into(),
        (0, 128, 0) => "Green".into(),
        (255, 255, 255) => "White".into(),
        (r, g, bb) => format!("ff{:02x}{:02x}{:02x}", r, g, bb),
    }
}

pub fn color_from_name(n: &str) -> Color32 {
    let n = n.trim();
    let named: &[(&str, Color32)] = &[
        ("Black", Color32::BLACK),
        ("Red", Color32::from_rgb(255, 0, 0)),
        ("Blue", Color32::from_rgb(0, 0, 255)),
        ("Green", Color32::from_rgb(0, 128, 0)),
        ("Lime", Color32::from_rgb(0, 255, 0)),
        ("Yellow", Color32::from_rgb(255, 255, 0)),
        ("Fuchsia", Color32::from_rgb(255, 0, 255)),
        ("Aqua", Color32::from_rgb(0, 255, 255)),
        ("Maroon", Color32::from_rgb(128, 0, 0)),
        ("Navy", Color32::from_rgb(0, 0, 128)),
        ("Olive", Color32::from_rgb(128, 128, 0)),
        ("Purple", Color32::from_rgb(128, 0, 128)),
        ("Teal", Color32::from_rgb(0, 128, 128)),
        ("Gray", Color32::from_rgb(128, 128, 128)),
        ("Silver", Color32::from_rgb(192, 192, 192)),
        ("White", Color32::WHITE),
        ("Brown", Color32::from_rgb(165, 42, 42)),
        ("Orange", Color32::from_rgb(255, 165, 0)),
    ];
    for (k, c) in named {
        if k.eq_ignore_ascii_case(n) {
            return *c;
        }
    }
    if n.len() == 8 {
        if let Ok(v) = u32::from_str_radix(n, 16) {
            return Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        }
    }
    Color32::BLACK
}

pub fn save_cin(s: &Study) -> String {
    let mut o = String::from("<CineGraph version=\"0.0\">\r\n<BAME>");
    for i in 0..=s.n_pt {
        let d = &s.data[i];
        let img = if i == 0 { s.image.as_str() } else { "" };
        o.push_str(&format!(
            "<ACTION PT2X=\"{}\" PT2Y=\"{}\" COORDX=\"{}\" COORDY=\"{}\" DIR=\"{}\" INTENSITE=\"{}\" INTENSITEC=\"{}\" SENS=\"{}\" CENTREROTA=\"{}\" IMAGE=\"{}\" COMMENTAIRE=\"{}\" />",
            d.pt2.x, d.pt2.y, d.coords.x, d.coords.y, b(d.dir), fmt_f32(d.intensite), b(d.intensite_c), b(d.sens), b(d.centre), esc(img), esc(&d.comment)
        ));
    }
    o.push_str("</BAME><TRACEANNEXE>");
    for i in 1..=s.n_tc {
        let t = &s.items[i];
        o.push_str(&format!(
            "<ELEMENT PT2X=\"{}\" PT2Y=\"{}\" COORDX=\"{}\" COORDY=\"{}\" TYPE=\"{}\" INTENSITE=\"{}\" SENS=\"{}\" COUL=\"{}\" />",
            t.pt2.x, t.pt2.y, t.coords.x, t.coords.y, t.kind, fmt_f32(t.intensite), b(t.sens), color_name(t.color)
        ));
    }
    o.push_str("</TRACEANNEXE><CARACTERISTIQUE>");
    o.push_str(&format!(
        "<COMPTEURS compteurPT=\"{}\" compteurTC=\"{}\" echelle=\"{}\" hscroll=\"{}\" vscroll=\"{}\" zoom=\"{}\" />",
        s.n_pt, s.n_tc, s.echelle, s.hscroll, s.vscroll, s.zoom
    ));
    o.push_str("</CARACTERISTIQUE><RESULTAT>");
    for i in 1..=s.n_pt {
        o.push_str(&format!(
            "<ACTION CONNU=\"{}\" INDES=\"{}\" />",
            b(s.results[i].connu),
            s.results[i].index
        ));
    }
    o.push_str("</RESULTAT></CineGraph>");
    o
}

fn att<'a>(n: &roxmltree::Node<'a, 'a>, k: &str) -> String {
    n.attribute(k).unwrap_or("").to_string()
}
fn ai(n: &roxmltree::Node, k: &str) -> i32 {
    parse_num(&att(n, k)).map(|v| v.round() as i32).unwrap_or(0)
}
fn af(n: &roxmltree::Node, k: &str) -> f32 {
    parse_num(&att(n, k)).unwrap_or(0.0) as f32
}
fn ab(n: &roxmltree::Node, k: &str) -> bool {
    let v = att(n, k);
    v.eq_ignore_ascii_case("true") || v == "1" || v == "-1"
}

pub enum LoadError {
    NotCompatible,
    Problem,
}

pub fn load_cin(text: &str) -> Result<Study, LoadError> {
    let doc = roxmltree::Document::parse(text).map_err(|_| LoadError::Problem)?;
    let root = doc.root_element();
    if root.tag_name().name() != "CineGraph" {
        return Err(LoadError::NotCompatible);
    }
    let mut s = Study::default();
    let mut n_res = 0;
    let mut n_items = 0;
    for sec in root.children().filter(|n| n.is_element()) {
        match sec.tag_name().name() {
            "BAME" => {
                let mut i = 0usize;
                for a in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "ACTION") {
                    if i > MAX_PT {
                        break;
                    }
                    let d = &mut s.data[i];
                    d.pt2 = P::new(ai(&a, "PT2X"), ai(&a, "PT2Y"));
                    d.coords = P::new(ai(&a, "COORDX"), ai(&a, "COORDY"));
                    d.dir = ab(&a, "DIR");
                    d.intensite = af(&a, "INTENSITE");
                    d.intensite_c = ab(&a, "INTENSITEC");
                    d.sens = ab(&a, "SENS");
                    d.centre = ab(&a, "CENTREROTA");
                    d.comment = att(&a, "COMMENTAIRE");
                    if i == 0 {
                        s.image = att(&a, "IMAGE");
                    }
                    i += 1;
                }
            }
            "TRACEANNEXE" => {
                for e in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "ELEMENT") {
                    if n_items >= MAX_TC {
                        break;
                    }
                    n_items += 1;
                    let t = &mut s.items[n_items];
                    t.pt2 = P::new(ai(&e, "PT2X"), ai(&e, "PT2Y"));
                    t.coords = P::new(ai(&e, "COORDX"), ai(&e, "COORDY"));
                    t.kind = ai(&e, "TYPE");
                    t.intensite = af(&e, "INTENSITE");
                    t.sens = ab(&e, "SENS");
                    t.color = color_from_name(&att(&e, "COUL"));
                }
            }
            "RESULTAT" => {
                for a in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "ACTION") {
                    if n_res >= MAX_PT {
                        break;
                    }
                    n_res += 1;
                    s.results[n_res].connu = ab(&a, "CONNU");
                    s.results[n_res].index = ai(&a, "INDES").max(0) as usize;
                }
            }
            "CARACTERISTIQUE" => {
                for c in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "COMPTEURS") {
                    s.n_pt = (ai(&c, "compteurPT").max(0) as usize).min(MAX_PT);
                    s.n_tc = (ai(&c, "compteurTC").max(0) as usize).min(MAX_TC);
                    let e = ai(&c, "echelle");
                    s.echelle = if e > 0 && e <= 50000 { e } else { 10000 };
                    let h = ai(&c, "hscroll");
                    let v = ai(&c, "vscroll");
                    s.hscroll = if (500..=1000).contains(&h) { h } else { 500 };
                    s.vscroll = if (500..=1000).contains(&v) { v } else { 500 };
                    s.zoom = ai(&c, "zoom");
                }
            }
            _ => {}
        }
    }
    if n_items < s.n_tc {
        s.n_tc = n_items;
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_example() {
        let s = match load_cin(include_str!("../samples/exemple.cin")) {
            Ok(s) => s,
            Err(_) => panic!("load"),
        };
        assert_eq!(s.n_pt, 2);
        assert_eq!(s.n_tc, 4);
        assert_eq!(analyse_bilan(&s), RESOLUBLE);
        let t = theoretical(&s).unwrap();
        assert!((t[2].unwrap() - 3.0).abs() < 1e-9);
        assert_eq!(correction(&s, true), "     Erreur relative : 9,99 %");
        let r = correction(&s, false);
        assert!(r.contains("Vitesse 2 = 3 m.s-1"), "{r}");
        // round trip
        let s2 = match load_cin(&save_cin(&s)) {
            Ok(s) => s,
            Err(_) => panic!("reload"),
        };
        assert_eq!(s2.n_tc, 4);
        assert!((s2.data[1].intensite - 1.5).abs() < 1e-6);
        assert_eq!(s2.items[2].color, Color32::from_rgb(0, 128, 0));
        let c = compare(&s, &s2);
        assert!(c.contains("2 vitesse(s) bonne(s) à 10% d'erreur."), "{c}");
    }

    #[test]
    fn scale() {
        assert_eq!(slider_to_t(40), 10000);
        assert!((px_per_ms(10000) - 333.333333).abs() < 1e-3);
        assert_eq!(t_to_slider(1000), 30);
    }
}
