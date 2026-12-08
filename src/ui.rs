//! Window, menus, panels, dialogs and mouse behaviour (see MECHANICS.md).

use crate::model::*;
use crate::paint::{self, Overlay, Picture, View};
use eframe::egui;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui,
};
use std::collections::VecDeque;

const ETAT: [&str; 20] = [
    "En attente de commande",
    "Choisir l'image du système à étudier",
    "Localiser un point particulier",
    "Glisser, puis relacher le bouton pour déposer ce point",
    "Cliquer pour valider la direction",
    "Localiser un point",
    "Situer un premier point de passage",
    "Situer un second point de passage",
    "Choisir une droite ou une vitesse",
    "Choisir un point de départ du vecteur",
    "Orienter et diriger ce vecteur",
    "Sélectionner un vecteur existant",
    "Donner un module au vecteur",
    "Sélectionner un point de départ",
    "Sélectionner un point d'arriver",
    "Sélectionner une première vitesse ou droite",
    "Sélectionner une seconde vitesse ou droite",
    "Choisir un vecteur à associer",
    "Choisir un centre",
    "Placer le cercle",
];

const PROF_MSG: &str = "Attention pour effectuer cette action il faut débloquer le mode prof.";
const FORM_BG: Color32 = Color32::from_rgb(240, 240, 240);
const GROUP_BORDER: Color32 = Color32::from_rgb(213, 223, 229);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Node {
    Root(usize),
    Image,
    Data(usize),
    Res(usize),
    Item(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    DeleteData(usize),
    DeleteItem(usize),
    DeleteImage,
    ReplaceImage,
    NewStudy,
    OpenStudy,
}

enum MsgKind {
    Ok,
    YesNo(Act),
}

struct Msg {
    title: String,
    text: String,
    kind: MsgKind,
}

struct F2 {
    tag: usize,
    dir: u8, // 0 inconnue, 1 horizontale, 2 verticale, 3 inclinée
    known: bool,
    text: String,
    centre: bool,
    comment: String,
}

struct F8 {
    snap: Study,
    h0: i32,
    v0: i32,
    z0: i32,
    zoom_ok: bool,
}

struct PrintJob {
    frames: u32,
    drawing: bool,
    report: bool,
}

#[derive(PartialEq)]
enum ShotFor {
    Cli,
    Print,
}

pub struct App {
    s: Study,
    corr: Option<Study>,
    state: usize,
    accro1: Option<P>,
    accro2: Option<P>,
    prof: bool,
    mdp: String,
    pic: Option<(String, egui::TextureHandle, [usize; 2])>,
    slider: i32,
    tree_open: [bool; 4],
    tree_sel: Option<Node>,
    form2: Option<F2>,
    form3: Option<usize>,
    assoc_queue: VecDeque<usize>,
    form5: Option<String>,
    dialog1: Option<String>,
    form6: Option<(bool, bool, bool)>,
    form8: Option<F8>,
    possec: bool,
    color_edit: Option<(usize, Color32)>,
    form2_hidden: Option<F2>,
    dir_tag: Option<usize>,
    msgs: Vec<Msg>,
    vec_def: bool,
    vec_text: String,
    loupe: bool,
    ploupe: Option<std::process::Child>,
    loupe_zoom: f32,
    last_mouse: Option<P>,
    press_on_canvas: bool,
    shot_path: Option<String>,
    frames: u32,
    shot_pending: Option<ShotFor>,
    print: Option<PrintJob>,
}

fn settings_path() -> std::path::PathBuf {
    let base = std::env::var("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("."));
    base.join("CineGraph").join("mdp.txt")
}

pub fn app_icon() -> Option<egui::IconData> {
    // simple original icon: white square with a brown arrow
    let n = 32usize;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = (y * n + x) * 4;
            let border = x == 0 || y == 0 || x == n - 1 || y == n - 1;
            let on_arrow = (x as i32 - y as i32).abs() <= 1 && x > 5 && x < 26
                || (y == 6 && (18..27).contains(&x))
                || (x == 26 && (6..15).contains(&y));
            let c = if border {
                [60, 60, 60, 255]
            } else if on_arrow {
                [165, 42, 42, 255]
            } else {
                [255, 255, 255, 255]
            };
            rgba[i..i + 4].copy_from_slice(&c);
        }
    }
    // arrow tip at top right: flip vertically so it points up-right
    let mut flipped = vec![0u8; n * n * 4];
    for y in 0..n {
        let src = (n - 1 - y) * n * 4;
        flipped[y * n * 4..(y + 1) * n * 4].copy_from_slice(&rgba[src..src + n * 4]);
    }
    Some(egui::IconData { rgba: flipped, width: n as u32, height: n as u32 })
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for path in ["C:\\Windows\\Fonts\\micross.ttf", "C:\\Windows\\Fonts\\tahoma.ttf", "C:\\Windows\\Fonts\\segoeui.ttf"] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("sys".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "sys".into());
            break;
        }
    }
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = FORM_BG;
    style.visuals.window_fill = FORM_BG;
    style.visuals.window_corner_radius = CornerRadius::ZERO;
    style.visuals.menu_corner_radius = CornerRadius::ZERO;
    let w = &mut style.visuals.widgets;
    for wv in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.noninteractive, &mut w.open] {
        wv.corner_radius = CornerRadius::same(2);
        wv.fg_stroke.color = Color32::BLACK;
    }
    w.inactive.weak_bg_fill = Color32::from_rgb(225, 225, 225);
    w.inactive.bg_fill = Color32::from_rgb(225, 225, 225);
    w.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(173, 173, 173));
    w.hovered.weak_bg_fill = Color32::from_rgb(229, 241, 251);
    w.hovered.bg_fill = Color32::from_rgb(229, 241, 251);
    w.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0, 120, 215));
    w.hovered.expansion = 0.0;
    w.active.weak_bg_fill = Color32::from_rgb(204, 228, 247);
    w.active.bg_fill = Color32::from_rgb(204, 228, 247);
    w.active.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0, 84, 153));
    w.active.expansion = 0.0;
    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(11.0));
    style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(11.0));
    style.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(13.0));
    style.text_styles.insert(egui::TextStyle::Small, FontId::proportional(9.0));
    style.spacing.button_padding = vec2(1.0, 1.0);
    style.spacing.menu_margin = egui::Margin::same(2);
    ctx.set_style(style);
}

impl App {
    pub fn new(cc: &eframe::CreationContext, shot: Option<String>, open_file: Option<String>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let mdp = std::fs::read_to_string(settings_path()).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "CORRECTION".into());
        let mut app = App {
            s: Study::default(),
            corr: None,
            state: 0,
            accro1: None,
            accro2: None,
            prof: false,
            mdp,
            pic: None,
            slider: 40,
            tree_open: [false; 4],
            tree_sel: None,
            form2: None,
            form3: None,
            assoc_queue: VecDeque::new(),
            form5: None,
            dialog1: None,
            form6: None,
            form8: None,
            possec: false,
            color_edit: None,
            form2_hidden: None,
            dir_tag: None,
            msgs: vec![],
            vec_def: false,
            vec_text: String::new(),
            loupe: false,
            ploupe: None,
            loupe_zoom: 3.0,
            last_mouse: None,
            press_on_canvas: false,
            shot_path: shot,
            frames: 0,
            shot_pending: None,
            print: None,
        };
        if let Some(f) = open_file {
            app.open_path(&cc.egui_ctx, &f);
        }
        app
    }

    fn msg(&mut self, text: &str) {
        self.msgs.push(Msg { title: "Cinématique graphique".into(), text: text.into(), kind: MsgKind::Ok });
    }
    fn msg_t(&mut self, title: &str, text: &str) {
        self.msgs.push(Msg { title: title.into(), text: text.into(), kind: MsgKind::Ok });
    }
    fn ask(&mut self, text: &str, act: Act) {
        self.msgs.push(Msg { title: "Cinématique graphique".into(), text: text.into(), kind: MsgKind::YesNo(act) });
    }

    fn modal_open(&self) -> bool {
        !self.msgs.is_empty() || self.form5.is_some() || self.dialog1.is_some() || self.form6.is_some() || self.color_edit.is_some()
    }

    // ------------------------------------------------------------ study operations

    fn raz(&mut self) {
        let ech = self.s.echelle;
        self.s = Study::default();
        self.s.echelle = ech;
        self.possec = false;
        self.pic = None;
        self.accro1 = None;
        self.accro2 = None;
        self.form2 = None;
        self.form3 = None;
        self.assoc_queue.clear();
        self.tree_sel = None;
        self.state = 0;
    }

    fn load_picture(&mut self, ctx: &egui::Context, path: &str) -> bool {
        match image::open(path) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let ci = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let tex = ctx.load_texture("picture", ci, egui::TextureOptions::LINEAR);
                self.pic = Some((path.to_string(), tex, size));
                true
            }
            Err(_) => {
                self.pic = None;
                false
            }
        }
    }

    fn chargement_image(&mut self, ctx: &egui::Context) {
        self.state = 1;
        let f = rfd::FileDialog::new()
            .set_title(ETAT[1])
            .add_filter("Images", &["bmp", "jpg", "jpeg", "png", "gif"])
            .add_filter("Tous les fichiers", &["*"])
            .pick_file();
        self.state = 0;
        if let Some(p) = f {
            let ps = p.to_string_lossy().to_string();
            if self.load_picture(ctx, &ps) {
                self.s.image = ps;
            } else {
                self.s.image.clear();
                self.msg("Erreur d'ouverture de l'image\nOpération annulée");
            }
        }
    }

    fn open_path(&mut self, ctx: &egui::Context, path: &str) {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => {
                self.msg("Problème d'ouverture du script.");
                return;
            }
        };
        match load_cin(&text) {
            Ok(st) => {
                self.raz();
                self.s = st;
                self.slider = t_to_slider(self.s.echelle);
                if !self.s.image.is_empty() {
                    let img = self.s.image.clone();
                    if !self.load_picture(ctx, &img) {
                        // try next to the .cin file
                        let alt = std::path::Path::new(path).with_file_name(std::path::Path::new(&img).file_name().unwrap_or_default());
                        let alts = alt.to_string_lossy().to_string();
                        if self.load_picture(ctx, &alts) {
                            self.s.image = alts;
                        }
                    }
                }
                paint::update_tips(&mut self.s);
            }
            Err(LoadError::NotCompatible) => self.msg_t("Erreur d'ouverture de fichier", "Fichier xml non compatible."),
            Err(LoadError::Problem) => self.msg("Problème d'ouverture du script."),
        }
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Fichier CineGraph (*.cin)", &["cin"]).pick_file() {
            self.open_path(ctx, &p.to_string_lossy());
        }
    }

    fn save_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Fichier CineGraph (*.cin)", &["cin"]).save_file() {
            let mut p = p;
            if p.extension().is_none() {
                p.set_extension("cin");
            }
            let _ = std::fs::write(&p, save_cin(&self.s));
        }
    }

    fn load_correction(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("Fichier CineGraph (*.cin)", &["cin"]).pick_file() else { return };
        let Ok(text) = std::fs::read_to_string(&p) else {
            self.msg("Problème d'ouverture du script.");
            return;
        };
        match load_cin(&text) {
            Ok(mut c) => {
                // OpenXMLC: adapt to the current picture position and zoom
                let dx = c.hscroll - self.s.hscroll;
                let dy = c.vscroll - self.s.vscroll;
                let dz = c.zoom - self.s.zoom;
                let f = 1.0 - dz as f64 / 40.0;
                let tr = |p: &mut P, dx: i32, dy: i32| {
                    p.x = (p.x as f64 * f - dx as f64).round() as i32;
                    p.y = (p.y as f64 * f - dy as f64).round() as i32;
                };
                for i in 1..=c.n_pt {
                    tr(&mut c.data[i].coords, dx, dy);
                    tr(&mut c.data[i].pt2, dx, dy);
                }
                for i in 1..=c.n_tc {
                    tr(&mut c.items[i].coords, dx, dy);
                    tr(&mut c.items[i].pt2, dx, dy);
                }
                self.corr = Some(c);
            }
            Err(LoadError::NotCompatible) => self.msg_t("Erreur d'ouverture de fichier", "Fichier xml non compatible."),
            Err(LoadError::Problem) => self.msg("Problème d'ouverture du script."),
        }
    }

    fn delete_data(&mut self, i: usize) {
        if i == 0 || i > self.s.n_pt {
            return;
        }
        for k in i..self.s.n_pt {
            self.s.data[k] = self.s.data[k + 1].clone();
            self.s.results[k] = self.s.results[k + 1];
        }
        self.s.n_pt -= 1;
        if let Some(f) = &self.form2 {
            if f.tag > self.s.n_pt {
                self.form2 = None;
            }
        }
    }

    fn delete_item(&mut self, i: usize) {
        if i == 0 || i > self.s.n_tc {
            return;
        }
        for k in i..=self.s.n_tc {
            self.s.items[k] = self.s.items[k + 1].clone();
        }
        self.s.n_tc -= 1;
    }

    fn do_act(&mut self, ctx: &egui::Context, a: Act) {
        match a {
            Act::DeleteData(i) => self.delete_data(i),
            Act::DeleteItem(i) => self.delete_item(i),
            Act::DeleteImage => {
                self.s.image.clear();
                self.pic = None;
                self.state = 0;
            }
            Act::ReplaceImage => self.chargement_image(ctx),
            Act::NewStudy => self.raz(),
            Act::OpenStudy => self.open_dialog(ctx),
        }
    }

    fn require_prof(&mut self) -> bool {
        if !self.prof {
            self.msg(PROF_MSG);
            self.form5 = Some(String::new());
            return false;
        }
        true
    }

    fn charger_image_cmd(&mut self, ctx: &egui::Context) {
        if self.s.image.is_empty() {
            self.chargement_image(ctx);
        } else {
            self.ask("Voulez vous supprimer cette image ?", Act::ReplaceImage);
        }
    }

    fn def_am(&mut self) {
        self.state = 2;
        self.msg_t(
            "Sélection des points d'application des actions mécaniques :",
            "> Clic gauche : création d'un point particulier connu\n> Clic droit : arrêter la création",
        );
    }

    fn mep_image(&mut self) {
        if self.s.image.is_empty() {
            self.msg("Pour accéder à cette fonction il faut d'abord ajouter une image.");
            return;
        }
        self.form8 = Some(F8 { snap: self.s.clone(), h0: self.s.hscroll, v0: self.s.vscroll, z0: self.s.zoom, zoom_ok: !self.possec });
    }

    /// ReCalcTrace: keep the drawings attached to the picture when it moves or zooms.
    fn recalc_trace(&mut self) {
        let Some(f8) = &self.form8 else { return };
        let o0 = ((f8.h0 - 500) as f64, 30.0 + (f8.v0 - 500) as f64);
        let s0 = 1.0 + f8.z0 as f64 / 20.0;
        let o1 = ((self.s.hscroll - 500) as f64, 30.0 + (self.s.vscroll - 500) as f64);
        let s1 = 1.0 + self.s.zoom as f64 / 20.0;
        let r = s1 / s0;
        let tr = |p: P| P::new((o1.0 + (p.x as f64 - o0.0) * r).round() as i32, (o1.1 + (p.y as f64 - o0.1) * r).round() as i32);
        let snap = f8.snap.clone();
        for i in 1..=snap.n_pt.min(self.s.n_pt) {
            let (a, d) = (&snap.data[i], &mut self.s.data[i]);
            d.coords = tr(a.coords);
            d.pt2 = tr(a.pt2);
            d.pt1bis = tr(a.pt1bis);
            d.pt2bis = tr(a.pt2bis);
            d.pt_ext = tr(a.pt_ext);
        }
        for i in 1..=snap.n_tc.min(self.s.n_tc) {
            let (a, t) = (&snap.items[i], &mut self.s.items[i]);
            t.coords = tr(a.coords);
            t.pt2 = tr(a.pt2);
            t.pt1bis = tr(a.pt1bis);
            t.pt2bis = tr(a.pt2bis);
            t.pt_ext = tr(a.pt_ext);
        }
    }

    fn init_form2(&mut self, tag: usize) {
        let d = &mut self.s.data[tag];
        d.pt2bis = d.pt2;
        let dir = if !d.dir {
            0
        } else if d.pt2.y == d.coords.y {
            1
        } else if d.pt2.x == d.coords.x {
            2
        } else {
            3
        };
        self.form2 = Some(F2 {
            tag,
            dir,
            known: d.intensite_c,
            text: if d.intensite_c { fmt_f32(d.intensite) } else { String::new() },
            centre: d.centre,
            comment: d.comment.clone(),
        });
        self.form3 = None;
        self.form5 = None;
    }

    fn asso_vam(&mut self) {
        self.assoc_queue.clear();
        for i in 1..=self.s.n_pt {
            if !self.s.results[i].connu && !self.s.data[i].centre {
                self.assoc_queue.push_back(i);
            }
        }
        self.form3 = self.assoc_queue.pop_front();
        if self.form3.is_some() {
            self.form2 = None;
        }
    }

    fn print_cmd(&mut self) {
        self.form6 = Some((true, self.prof, self.prof));
    }

    // ------------------------------------------------------------ snapping

    /// Snap rule used by every construction click / move: data points, known velocity tips,
    /// construction points, vector tips (last match wins). Returns the point and whether it snapped.
    fn snap(&self, m: P, skip_data: Option<usize>, skip_item: Option<usize>) -> (P, bool) {
        let s = &self.s;
        let mut r = m;
        let mut ok = false;
        for i in 1..=s.n_pt {
            if Some(i) == skip_data {
                continue;
            }
            let d = &s.data[i];
            if d.coords.hit(m) {
                r = d.coords;
                ok = true;
            }
            if d.intensite_c && d.pt_ext.hit(m) {
                r = d.pt_ext;
                ok = true;
            }
        }
        for i in 1..=s.n_tc {
            if Some(i) == skip_item {
                continue;
            }
            let t = &s.items[i];
            if t.coords.hit(m) {
                r = t.coords;
                ok = true;
            }
            if t.kind == 4 && t.pt_ext.hit(m) {
                r = t.pt_ext;
                ok = true;
            }
        }
        (r, ok)
    }

    fn new_item(&mut self, kind: i32, at: P) -> usize {
        self.s.n_tc += 1;
        let n = self.s.n_tc;
        let keep = self.s.items[n].intensite;
        self.s.items[n] = Item { kind, coords: at, ..Default::default() };
        if kind == 4 {
            self.s.items[n].intensite = keep;
        }
        n
    }

    // ------------------------------------------------------------ mouse (Form1_Mouse*)

    fn on_click(&mut self, m: P, left: bool) {
        let n_tc = self.s.n_tc;
        // Etat2: create data points
        if self.state == 2 {
            if left {
                if self.s.n_pt < MAX_PT {
                    self.s.n_pt += 1;
                    let n = self.s.n_pt;
                    self.s.data[n] = Data { coords: m, ..Default::default() };
                    self.s.results[n] = Res::default();
                }
            } else {
                self.state = 0;
            }
        }
        if self.state == 0 {
            let mut done = false;
            for i in 1..=self.s.n_pt {
                if self.s.data[i].coords.hit(m) {
                    for k in 1..=self.s.n_pt {
                        self.s.data[k].check_pt = false;
                    }
                    self.s.data[i].check_pt = true;
                    if !left {
                        self.ask("Voulez vous supprimer cette donnée ?", Act::DeleteData(i));
                        done = true;
                        break;
                    }
                }
            }
            if !done {
                for i in 1..=self.s.n_tc {
                    if self.s.items[i].coords.hit(m) {
                        for k in 1..=self.s.n_tc {
                            self.s.items[k].check_pt = false;
                        }
                        self.s.items[i].check_pt = true;
                        if !left {
                            self.ask("Voulez vous supprimer ce tracé complémentaire ?", Act::DeleteItem(i));
                            break;
                        }
                    }
                }
            }
        }
        // Etat5: point
        if self.state == 5 {
            if left {
                if n_tc < MAX_TC {
                    self.new_item(1, m);
                }
            }
            self.state = 0;
        }
        // Etat8: perpendicular line
        if self.state == 8 {
            if left {
                if n_tc < MAX_TC {
                    let mut src: Option<(P, P)> = None;
                    for i in 1..=self.s.n_tc {
                        let t = &self.s.items[i];
                        if t.coords.hit(m) && (t.kind == 2 || t.kind == 4) {
                            src = Some((t.coords, t.pt2));
                            break;
                        }
                    }
                    if src.is_none() {
                        for i in 1..=self.s.n_pt {
                            let d = &self.s.data[i];
                            if d.coords.hit(m) && d.dir {
                                src = Some((d.coords, d.pt2));
                                break;
                            }
                        }
                    }
                    if let Some((c, p2)) = src {
                        let n = self.new_item(2, c);
                        self.s.items[n].pt2 = P::new(p2.y - c.y + c.x, c.x - p2.x + c.y);
                        self.state = 0;
                        self.accro1 = None;
                        self.accro2 = None;
                    }
                }
            } else {
                self.state = 0;
                self.accro1 = None;
                self.accro2 = None;
            }
        }
        // Etat11: copy of a vector
        if self.state == 11 {
            if left {
                if n_tc < MAX_TC {
                    let mut made = false;
                    for i in 1..=self.s.n_pt {
                        let d = self.s.data[i].clone();
                        if d.coords.hit(m) && d.intensite_c {
                            let (vx, vy) = if !d.sens {
                                (d.coords.x - d.pt2.x, d.coords.y - d.pt2.y)
                            } else {
                                (d.pt2.x - d.coords.x, d.pt2.y - d.coords.y)
                            };
                            let n = self.new_item(4, P::new(d.coords.x + 10, d.coords.y + 10));
                            self.s.items[n].pt2 = P::new(d.coords.x - vx + 10, d.coords.y - vy + 10);
                            self.s.items[n].intensite = d.intensite;
                            made = true;
                            break;
                        }
                    }
                    if !made {
                        for i in 1..=self.s.n_tc {
                            let t = self.s.items[i].clone();
                            if t.coords.hit(m) && t.kind == 4 {
                                let n = self.new_item(4, P::new(t.coords.x + 10, t.coords.y + 10));
                                self.s.items[n].pt2 = P::new(t.pt2.x + 10, t.pt2.y + 10);
                                self.s.items[n].intensite = t.intensite;
                                self.s.items[n].color = t.color;
                                made = true;
                                break;
                            }
                        }
                    }
                    if made {
                        self.state = 0;
                        self.accro1 = None;
                        self.accro2 = None;
                    }
                }
            } else {
                self.state = 0;
                self.accro1 = None;
                self.accro2 = None;
            }
        }
        // Etat17: choose the vector to associate
        if self.state == 17 {
            if left {
                let mut found = None;
                for i in 1..=self.s.n_tc {
                    if self.s.items[i].coords.hit(m) && self.s.items[i].kind == 4 {
                        found = Some(i);
                        break;
                    }
                }
                if let (Some(i), Some(tag)) = (found, self.form3) {
                    self.s.results[tag].index = i;
                    self.state = 0;
                    self.accro1 = None;
                    self.accro2 = None;
                }
            } else {
                self.state = 0;
                self.accro1 = None;
                self.accro2 = None;
            }
        }
        // Etat7: second point of a line
        if self.state == 7 {
            if left {
                let n = self.s.n_tc;
                let (p, _) = self.snap(m, None, None);
                self.s.items[n].pt2 = p;
            } else {
                self.s.n_tc = self.s.n_tc.saturating_sub(1);
            }
            self.state = 0;
            self.accro1 = None;
            self.accro2 = None;
        }
        // Etat6: first point of a line
        if self.state == 6 {
            if left {
                if n_tc < MAX_TC {
                    let (p, _) = self.snap(m, None, None);
                    let n = self.new_item(2, p);
                    self.s.items[n].pt2 = p;
                    self.state = 7;
                }
            } else {
                self.state = 0;
            }
        }
        // Etat10: direction of a new vector
        if self.state == 10 {
            if left {
                let n = self.s.n_tc;
                let (p, _) = self.snap(m, None, Some(n));
                self.s.items[n].pt2 = p;
            } else {
                self.s.n_tc = self.s.n_tc.saturating_sub(1);
            }
            self.state = 0;
            self.accro1 = None;
            self.accro2 = None;
        }
        // Etat9: start of a new vector (magnitude already typed)
        if self.state == 9 {
            if left {
                if n_tc < MAX_TC {
                    let (p, _) = self.snap(m, None, None);
                    let n = self.new_item(4, p);
                    self.s.items[n].pt2 = p;
                    self.state = 10;
                }
            } else {
                self.state = 0;
            }
        }
        // Etat14: end of a vector by 2 points
        if self.state == 14 {
            if left {
                let n = self.s.n_tc;
                let (p, _) = self.snap(m, None, Some(n));
                let t = &mut self.s.items[n];
                t.pt2 = p;
                let len = (((t.pt2.x - t.coords.x) as f64).powi(2) + ((t.pt2.y - t.coords.y) as f64).powi(2)).sqrt();
                t.intensite = (len / px_per_ms(self.s.echelle)) as f32;
            } else {
                self.s.n_tc = self.s.n_tc.saturating_sub(1);
            }
            self.state = 0;
            self.accro1 = None;
            self.accro2 = None;
        }
        // Etat13: start of a vector by 2 points
        if self.state == 13 {
            if left {
                if n_tc < MAX_TC {
                    let (p, _) = self.snap(m, None, None);
                    let n = self.new_item(4, p);
                    self.s.items[n].intensite = 0.0;
                    self.s.items[n].pt2 = p;
                    self.state = 14;
                }
            } else {
                self.state = 0;
            }
        }
        // Etat19: point of the circle
        if self.state == 19 {
            if left {
                let n = self.s.n_tc;
                let (p, _) = self.snap(m, None, None);
                self.s.items[n].pt2 = p;
                let c = self.s.items[n - 1].coords;
                self.s.items[n - 1].pt2 = c;
                self.s.items[n - 1].coords = p;
            } else {
                self.s.n_tc = self.s.n_tc.saturating_sub(2);
            }
            self.state = 0;
            self.accro1 = None;
            self.accro2 = None;
        }
        // Etat18: centre of a circle
        if self.state == 18 {
            if left {
                if n_tc < MAX_TC - 1 {
                    let (p, _) = self.snap(m, None, None);
                    let a = self.new_item(2, p);
                    self.s.items[a].pt2 = p;
                    let b = self.new_item(3, p);
                    self.s.items[b].pt2 = p;
                    self.state = 19;
                }
            } else {
                self.state = 0;
            }
        }
    }

    fn on_down(&mut self, m: P, left: bool) {
        if self.state == 0 && left {
            let mut got = false;
            for i in 1..=self.s.n_tc {
                if self.s.items[i].coords.hit(m) {
                    for k in 1..=self.s.n_tc {
                        self.s.items[k].check_move = false;
                    }
                    let t = &mut self.s.items[i];
                    t.check_move = true;
                    t.pt2bis = t.pt2;
                    t.pt1bis = t.coords;
                    got = true;
                    self.state = 3;
                }
            }
            if !got {
                for i in 1..=self.s.n_pt {
                    if self.s.data[i].coords.hit(m) {
                        for k in 1..=self.s.n_pt {
                            self.s.data[k].check_move = false;
                        }
                        let d = &mut self.s.data[i];
                        d.check_move = true;
                        d.pt2bis = d.pt2;
                        d.pt1bis = d.coords;
                        self.state = 3;
                    }
                }
            }
        }
        if self.state == 4 {
            self.state = 0;
            self.accro1 = None;
            if let Some(mut f) = self.form2_hidden.take() {
                f.dir = 3;
                self.form2 = Some(f);
            }
            self.dir_tag = None;
        }
    }

    fn on_up(&mut self) {
        if self.state == 3 {
            self.state = 0;
            for k in 1..=self.s.n_pt {
                self.s.data[k].check_move = false;
            }
            for k in 1..=self.s.n_tc {
                self.s.items[k].check_move = false;
            }
            self.accro1 = None;
        }
    }

    fn on_double(&mut self, m: P) {
        if self.state == 0 || self.state == 3 {
            let mut opened = false;
            for i in 1..=self.s.n_pt {
                if self.s.data[i].coords.hit(m) {
                    for k in 1..=self.s.n_pt {
                        self.s.data[k].check_pt = false;
                    }
                    self.s.data[i].check_pt = true;
                    self.init_form2(i);
                    opened = true;
                }
            }
            if !opened {
                for i in 1..=self.s.n_tc {
                    if self.s.items[i].coords.hit(m) {
                        for k in 1..=self.s.n_tc {
                            self.s.items[k].check_pt = false;
                        }
                        self.s.items[i].check_pt = true;
                        self.color_edit = Some((i, self.s.items[i].color));
                    }
                }
            }
        }
    }

    fn on_move(&mut self, m: P) {
        let st = self.state;
        if st == 17 {
            self.accro1 = None;
            self.accro2 = None;
            for i in 1..=self.s.n_tc {
                let t = &self.s.items[i];
                if t.coords.hit(m) && t.kind == 4 {
                    self.accro1 = Some(t.coords);
                    break;
                }
            }
        }
        if st == 11 {
            self.accro1 = None;
            self.accro2 = None;
            for i in 1..=self.s.n_pt {
                let d = &self.s.data[i];
                if d.coords.hit(m) && d.intensite_c {
                    self.accro1 = Some(d.coords);
                }
            }
            for i in 1..=self.s.n_tc {
                let t = &self.s.items[i];
                if t.coords.hit(m) && t.kind == 4 {
                    self.accro1 = Some(t.coords);
                }
            }
        }
        if st == 8 || st == 15 || st == 16 {
            self.accro1 = None;
            self.accro2 = None;
            for i in 1..=self.s.n_pt {
                let d = &self.s.data[i];
                if d.coords.hit(m) && d.dir {
                    self.accro1 = Some(d.coords);
                }
            }
            for i in 1..=self.s.n_tc {
                let t = &self.s.items[i];
                if t.coords.hit(m) && (t.kind == 2 || t.kind == 4) {
                    self.accro1 = Some(t.coords);
                }
            }
        }
        if st == 3 {
            self.accro1 = None;
            for i in 1..=self.s.n_pt {
                if self.s.data[i].check_move {
                    let (p, ok) = self.snap(m, Some(i), None);
                    let d = &mut self.s.data[i];
                    d.coords = p;
                    if d.dir {
                        d.pt2 = P::new(d.pt2bis.x - d.pt1bis.x + p.x, d.pt2bis.y - d.pt1bis.y + p.y);
                    }
                    if ok {
                        self.accro1 = Some(p);
                    }
                    if self.form2.as_ref().map(|f| f.tag) == Some(i) {
                        self.form2 = None;
                    }
                }
            }
            for i in 1..=self.s.n_tc {
                if self.s.items[i].check_move {
                    let (p, ok) = self.snap(m, None, Some(i));
                    let t = &mut self.s.items[i];
                    t.coords = p;
                    t.pt2 = P::new(t.pt2bis.x - t.pt1bis.x + p.x, t.pt2bis.y - t.pt1bis.y + p.y);
                    if ok {
                        self.accro1 = Some(p);
                    }
                }
            }
        }
        if st == 4 {
            if let Some(tag) = self.dir_tag {
                let (p, ok) = self.snap(m, Some(tag), None);
                self.s.data[tag].pt2 = p;
                self.accro1 = if ok { Some(p) } else { None };
            }
        }
        if st == 6 || st == 9 || st == 13 || st == 18 {
            let (p, ok) = self.snap(m, None, None);
            self.accro1 = if ok { Some(p) } else { None };
        }
        if st == 19 || st == 7 {
            let n = self.s.n_tc;
            let (p, ok) = self.snap(m, None, Some(n));
            self.s.items[n].pt2 = p;
            if st == 19 && n >= 1 {
                self.s.items[n - 1].pt2 = p;
            }
            self.accro2 = if ok { Some(p) } else { None };
        }
        if st == 10 || st == 14 {
            let n = self.s.n_tc;
            let (p, ok) = self.snap(m, None, Some(n));
            let k = px_per_ms(self.s.echelle);
            let t = &mut self.s.items[n];
            t.pt2 = p;
            if st == 14 {
                let len = (((t.pt2.x - t.coords.x) as f64).powi(2) + ((t.pt2.y - t.coords.y) as f64).powi(2)).sqrt();
                t.intensite = (len / k) as f32;
            }
            self.accro1 = if ok { Some(p) } else { None };
        }
    }
}

// ================================================================ drawing helpers

fn group_box(p: &egui::Painter, r: Rect, title: &str) {
    p.rect_filled(r, CornerRadius::ZERO, FORM_BG);
    let top = r.top() + 7.0;
    let br = Rect::from_min_max(pos2(r.left() + 0.5, top), pos2(r.right() - 0.5, r.bottom() - 0.5));
    p.rect_stroke(br, CornerRadius::same(3), Stroke::new(1.0_f32, GROUP_BORDER), StrokeKind::Inside);
    let font = FontId::proportional(11.0);
    let g = p.layout_no_wrap(title.to_string(), font, Color32::BLACK);
    let tr = Rect::from_min_size(pos2(r.left() + 6.0, r.top()), vec2(g.size().x + 4.0, g.size().y));
    p.rect_filled(tr, CornerRadius::ZERO, FORM_BG);
    p.galley(pos2(r.left() + 8.0, r.top()), g, Color32::BLACK);
}

#[derive(Clone, Copy)]
enum Icon {
    New,
    Open,
    Save,
    Print,
    Layout,
    Zoom,
}

fn draw_icon(p: &egui::Painter, c: Pos2, icon: Icon) {
    let k = Stroke::new(1.0_f32, Color32::BLACK);
    match icon {
        Icon::New => {
            let r = Rect::from_center_size(c, vec2(16.0, 20.0));
            p.rect_filled(r, CornerRadius::ZERO, Color32::WHITE);
            p.rect_stroke(r, CornerRadius::ZERO, k, StrokeKind::Inside);
            p.line_segment([pos2(r.right() - 6.0, r.top()), pos2(r.right(), r.top() + 6.0)], k);
        }
        Icon::Open => {
            let body = Rect::from_min_size(c + vec2(-11.0, -4.0), vec2(20.0, 13.0));
            p.rect_filled(body, CornerRadius::ZERO, Color32::from_rgb(128, 128, 0));
            p.rect_filled(Rect::from_min_size(c + vec2(-11.0, -7.0), vec2(8.0, 4.0)), CornerRadius::ZERO, Color32::from_rgb(128, 128, 0));
            p.add(egui::Shape::convex_polygon(
                vec![c + vec2(-8.0, -1.0), c + vec2(12.0, -1.0), c + vec2(9.0, 9.0), c + vec2(-11.0, 9.0)],
                Color32::from_rgb(255, 255, 128),
                k,
            ));
        }
        Icon::Save => {
            let r = Rect::from_center_size(c, vec2(20.0, 20.0));
            p.rect_filled(r, CornerRadius::ZERO, Color32::from_rgb(110, 110, 30));
            p.rect_stroke(r, CornerRadius::ZERO, k, StrokeKind::Inside);
            p.rect_filled(Rect::from_min_size(r.min + vec2(4.0, 2.0), vec2(12.0, 7.0)), CornerRadius::ZERO, Color32::WHITE);
            p.rect_filled(Rect::from_min_size(r.min + vec2(5.0, 12.0), vec2(10.0, 7.0)), CornerRadius::ZERO, Color32::BLACK);
        }
        Icon::Print => {
            p.rect_filled(Rect::from_center_size(c + vec2(0.0, -6.0), vec2(12.0, 8.0)), CornerRadius::ZERO, Color32::WHITE);
            p.rect_stroke(Rect::from_center_size(c + vec2(0.0, -6.0), vec2(12.0, 8.0)), CornerRadius::ZERO, k, StrokeKind::Inside);
            let body = Rect::from_center_size(c + vec2(0.0, 2.0), vec2(20.0, 9.0));
            p.rect_filled(body, CornerRadius::same(1), Color32::from_rgb(150, 150, 150));
            p.rect_stroke(body, CornerRadius::same(1), k, StrokeKind::Inside);
            p.rect_filled(Rect::from_center_size(c + vec2(0.0, 8.0), vec2(12.0, 6.0)), CornerRadius::ZERO, Color32::WHITE);
            p.rect_stroke(Rect::from_center_size(c + vec2(0.0, 8.0), vec2(12.0, 6.0)), CornerRadius::ZERO, k, StrokeKind::Inside);
        }
        Icon::Layout => {
            let a = Rect::from_center_size(c + vec2(-3.0, -3.0), vec2(14.0, 14.0));
            let b = Rect::from_center_size(c + vec2(3.0, 3.0), vec2(14.0, 14.0));
            p.rect_filled(a, CornerRadius::ZERO, Color32::from_rgb(110, 110, 110));
            p.rect_filled(b, CornerRadius::ZERO, Color32::from_rgb(255, 255, 140));
            p.rect_stroke(b, CornerRadius::ZERO, k, StrokeKind::Inside);
        }
        Icon::Zoom => {
            p.circle_filled(c + vec2(-3.0, -3.0), 7.0, Color32::from_rgb(200, 225, 255));
            p.circle_stroke(c + vec2(-3.0, -3.0), 7.0, Stroke::new(1.5_f32, Color32::from_rgb(40, 70, 140)));
            p.line_segment([c + vec2(2.0, 2.0), c + vec2(9.0, 9.0)], Stroke::new(3.0_f32, Color32::from_rgb(40, 70, 140)));
        }
    }
}

fn icon_button(ui: &mut Ui, r: Rect, icon: Icon, tip: &str) -> bool {
    let resp = ui.allocate_rect(r, Sense::click()).on_hover_text(tip);
    let p = ui.painter();
    let fill = if resp.is_pointer_button_down_on() {
        Color32::from_rgb(170, 170, 170)
    } else if resp.hovered() {
        Color32::from_rgb(205, 205, 205)
    } else {
        Color32::from_rgb(192, 192, 192)
    };
    p.rect_filled(r, CornerRadius::ZERO, fill);
    p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)), StrokeKind::Inside);
    draw_icon(p, r.center(), icon);
    resp.clicked()
}

fn put_btn(ui: &mut Ui, r: Rect, text: &str, enabled: bool) -> bool {
    ui.put(r, egui::Button::new(text).wrap_mode(egui::TextWrapMode::Extend).min_size(r.size())).clicked() && enabled
}

fn rel(o: Pos2, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(o + vec2(x, y), vec2(w, h))
}

impl App {
    fn node_text(&self, n: Node) -> String {
        match n {
            Node::Root(0) => "Image du système".into(),
            Node::Root(1) => "Bilan des vitesses".into(),
            Node::Root(2) => "Résolution".into(),
            Node::Root(_) => "Tracés complémentaires".into(),
            Node::Image => {
                if self.s.image.is_empty() {
                    "Sans image".into()
                } else {
                    std::path::Path::new(&self.s.image).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()
                }
            }
            Node::Data(i) => i.to_string(),
            Node::Res(i) => format!("Vitesse.{}", i),
            Node::Item(i) => {
                let pre = match self.s.items[i].kind {
                    1 => "P.",
                    2 => "L.",
                    3 => "C.",
                    _ => "V.",
                };
                format!("{}{}", pre, i)
            }
        }
    }

    fn tree_select(&mut self, n: Node) {
        self.tree_sel = Some(n);
        for k in 1..=self.s.n_pt {
            self.s.data[k].check_pt = false;
        }
        for k in 1..=self.s.n_tc {
            self.s.items[k].check_pt = false;
        }
        match n {
            Node::Data(i) => self.s.data[i].check_pt = true,
            Node::Item(i) => self.s.items[i].check_pt = true,
            _ => {}
        }
    }

    /// selectnoeud: double click on a tree node.
    fn tree_activate(&mut self, ctx: &egui::Context, n: Node) {
        match n {
            Node::Root(0) | Node::Image => self.charger_image_cmd(ctx),
            Node::Root(1) => self.def_am(),
            Node::Data(i) => self.init_form2(i),
            Node::Res(i) => {
                if !self.s.data[i].centre {
                    self.assoc_queue.clear();
                    self.form3 = Some(i);
                    self.form2 = None;
                }
            }
            Node::Item(i) => self.color_edit = Some((i, self.s.items[i].color)),
            _ => {}
        }
    }

    fn tree_delete(&mut self, n: Node) {
        self.form2 = None;
        self.form3 = None;
        match n {
            Node::Root(0) | Node::Image => self.ask("Voulez vous supprimer cet élément ?", Act::DeleteImage),
            Node::Data(i) | Node::Res(i) => self.ask("Voulez vous supprimer cet élément ?", Act::DeleteData(i)),
            Node::Item(i) => self.ask("Voulez vous supprimer cet élément ?", Act::DeleteItem(i)),
            _ => {}
        }
        self.tree_sel = None;
    }

    fn draw_tree(&mut self, ui: &mut Ui, ctx: &egui::Context, r: Rect) {
        let p = ui.painter().clone();
        p.rect_filled(r, CornerRadius::ZERO, Color32::WHITE);
        p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::from_rgb(130, 135, 144)), StrokeKind::Inside);
        let mut rows: Vec<(Node, usize, bool)> = vec![]; // node, depth, has children
        for root in 0..4 {
            let kids: Vec<Node> = match root {
                0 => vec![Node::Image],
                1 => (1..=self.s.n_pt).map(Node::Data).collect(),
                2 => (1..=self.s.n_pt).map(Node::Res).collect(),
                _ => (1..=self.s.n_tc).map(Node::Item).collect(),
            };
            rows.push((Node::Root(root), 0, !kids.is_empty()));
            if self.tree_open[root] {
                for k in kids {
                    rows.push((k, 1, false));
                }
            }
        }
        let inner = r.shrink(2.0);
        let mut clicked: Option<(Node, bool)> = None;
        let mut toggle: Option<usize> = None;
        egui::ScrollArea::vertical().id_salt("tree").max_height(inner.height()).show(
            &mut ui.new_child(egui::UiBuilder::new().max_rect(inner)),
            |ui| {
                ui.set_min_width(inner.width() - 14.0);
                let row_h = 16.0;
                for (n, depth, kids) in rows.iter().copied() {
                    let (rr, resp) = ui.allocate_exact_size(vec2(inner.width() - 14.0, row_h), Sense::click());
                    let x0 = rr.left() + 4.0 + depth as f32 * 19.0;
                    let pp = ui.painter();
                    // dotted connector
                    let dot = Color32::from_rgb(160, 160, 160);
                    pp.line_segment([pos2(x0 + 4.0, rr.center().y), pos2(x0 + 14.0, rr.center().y)], Stroke::new(1.0_f32, dot));
                    if depth == 0 && kids {
                        let b = Rect::from_center_size(pos2(x0 + 4.0, rr.center().y), vec2(9.0, 9.0));
                        pp.rect_filled(b, CornerRadius::ZERO, Color32::WHITE);
                        pp.rect_stroke(b, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::from_rgb(145, 145, 145)), StrokeKind::Inside);
                        pp.line_segment([b.center() - vec2(2.0, 0.0), b.center() + vec2(2.5, 0.0)], Stroke::new(1.0_f32, Color32::BLACK));
                        if let Node::Root(k) = n {
                            if !self.tree_open[k] {
                                pp.line_segment([b.center() - vec2(0.0, 2.0), b.center() + vec2(0.0, 2.5)], Stroke::new(1.0_f32, Color32::BLACK));
                            }
                            if resp.clicked() && ui.input(|i| i.pointer.interact_pos()).map(|q| b.expand(3.0).contains(q)).unwrap_or(false) {
                                toggle = Some(k);
                                continue;
                            }
                        }
                    }
                    let text = self.node_text(n);
                    let g = pp.layout_no_wrap(text, FontId::proportional(11.0), Color32::BLACK);
                    let tr = Rect::from_min_size(pos2(x0 + 16.0, rr.top() + 1.0), vec2(g.size().x + 4.0, row_h - 2.0));
                    let selected = self.tree_sel == Some(n);
                    let col = if selected {
                        pp.rect_filled(tr, CornerRadius::ZERO, Color32::from_rgb(0, 120, 215));
                        Color32::WHITE
                    } else {
                        Color32::BLACK
                    };
                    pp.galley_with_override_text_color(pos2(tr.left() + 2.0, rr.top() + 1.5), g, col);
                    if resp.double_clicked() {
                        clicked = Some((n, true));
                        if let Node::Root(k) = n {
                            toggle = Some(k);
                        }
                    } else if resp.clicked() {
                        clicked = Some((n, false));
                    }
                }
            },
        );
        if let Some(k) = toggle {
            self.tree_open[k] = !self.tree_open[k];
        }
        if let Some((n, dbl)) = clicked {
            self.tree_select(n);
            if dbl {
                self.tree_activate(ctx, n);
            }
        }
    }

    fn menus(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu")
            .exact_height(24.0)
            .frame(egui::Frame::new().fill(Color32::from_rgb(245, 246, 247)).inner_margin(egui::Margin::symmetric(2, 2)))
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("Résolution", |ui| {
                        ui.set_min_width(238.0);
                        if ui.button("1- Charger une image").clicked() {
                            ui.close_menu();
                            self.charger_image_cmd(ctx);
                        }
                        if ui.button("2- Faire le bilan des vitesses").clicked() {
                            ui.close_menu();
                            self.def_am();
                        }
                        if ui.button("3- Analyser le bilan").clicked() {
                            ui.close_menu();
                            let t = analyse_bilan(&self.s);
                            self.msg(&t);
                        }
                        if ui.button("4- Associer vecteurs et vitesses").clicked() {
                            ui.close_menu();
                            self.asso_vam();
                        }
                        if ui.button("5- Analyser le résultat").clicked() {
                            ui.close_menu();
                            let t = correction(&self.s, true);
                            self.msg(&t);
                        }
                    });
                    ui.menu_button("Fichier", |ui| {
                        ui.set_min_width(198.0);
                        if ui.button("Enregistrer").clicked() {
                            ui.close_menu();
                            self.save_dialog();
                        }
                        if ui.button("Ouvrir").clicked() {
                            ui.close_menu();
                            self.ask("Charger un document supprimera l'étude en cours. Confirmez-vous la commande ?", Act::OpenStudy);
                        }
                        if ui.button("Imprimer").clicked() {
                            ui.close_menu();
                            self.print_cmd();
                        }
                        if ui.button("Nouveau").clicked() {
                            ui.close_menu();
                            self.ask("Etes vous certain de vouloir tout supprimer ?", Act::NewStudy);
                        }
                        if ui.button("Mise en page de l'image").clicked() {
                            ui.close_menu();
                            self.mep_image();
                        }
                        if ui.button("Zoom Curseur").clicked() {
                            ui.close_menu();
                            self.zoom_curseur();
                        }
                    });
                    ui.menu_button("Menu prof", |ui| {
                        ui.set_min_width(226.0);
                        if ui.button("Débloquer").clicked() {
                            ui.close_menu();
                            self.form5 = Some(String::new());
                        }
                        if ui.button("Changer le mot de passe").clicked() {
                            ui.close_menu();
                            if self.require_prof() {
                                self.dialog1 = Some(self.mdp.clone());
                            }
                        }
                        if ui.button("Mettre en mémoire un corrigé").clicked() {
                            ui.close_menu();
                            if self.require_prof() {
                                self.load_correction();
                            }
                        }
                        if ui.button("Comparer avec un corrigé").clicked() {
                            ui.close_menu();
                            if self.require_prof() {
                                let c = self.corr.clone().unwrap_or_default();
                                let r = compare(&self.s, &c);
                                self.msg(&r);
                            }
                        }
                        if ui.button("Corriger le bilan cinématique").clicked() {
                            ui.close_menu();
                            if self.require_prof() {
                                let t = format!(
                                    "La résolution avec ce bilan des données cinématiques donne les résultats suivants : \n{}",
                                    correction(&self.s, false)
                                );
                                self.msg(&t);
                            }
                        }
                    });
                });
            });
    }

    fn side_panels(&mut self, ctx: &egui::Context) {
        let sr = ctx.screen_rect();
        let x = sr.right() - 189.0;
        // Etude en cours
        egui::Area::new(Id::new("gb1")).fixed_pos(pos2(x, 27.0)).order(egui::Order::Middle).show(ctx, |ui| {
            let r = Rect::from_min_size(pos2(x, 27.0), vec2(177.0, 212.0));
            ui.allocate_rect(r, Sense::hover());
            group_box(ui.painter(), r, "Etude en cours");
            self.draw_tree(ui, ctx, rel(r.min, 10.0, 20.0, 157.0, 179.0));
        });
        // Outils standards
        egui::Area::new(Id::new("gb4")).fixed_pos(pos2(x, 245.0)).order(egui::Order::Middle).show(ctx, |ui| {
            let r = Rect::from_min_size(pos2(x, 245.0), vec2(177.0, 131.0));
            ui.allocate_rect(r, Sense::hover());
            group_box(ui.painter(), r, "Outils standards");
            let o = r.min;
            if icon_button(ui, rel(o, 6.0, 19.0, 36.0, 35.0), Icon::New, "Nouveau") {
                self.ask("Etes vous certain de vouloir tout supprimer ?", Act::NewStudy);
            }
            if icon_button(ui, rel(o, 72.0, 19.0, 33.0, 35.0), Icon::Open, "Ouvrir") {
                self.ask("Charger un document supprimera l'étude en cours. Confirmez-vous la commande ?", Act::OpenStudy);
            }
            if icon_button(ui, rel(o, 133.0, 19.0, 38.0, 35.0), Icon::Save, "Enregistrer") {
                self.save_dialog();
            }
            if icon_button(ui, rel(o, 6.0, 70.0, 36.0, 35.0), Icon::Print, "Imprimer") {
                self.print_cmd();
            }
            if icon_button(ui, rel(o, 72.0, 71.0, 33.0, 34.0), Icon::Layout, "Mise en page de l'image") {
                self.mep_image();
            }
            if icon_button(ui, rel(o, 133.0, 70.0, 38.0, 35.0), Icon::Zoom, "Zoom Curseur") {
                self.zoom_curseur();
            }
        });
        // Tracés complémentaires / Définition du vecteur
        let y2 = sr.bottom() - 327.0;
        egui::Area::new(Id::new("gb2")).fixed_pos(pos2(x, y2)).order(egui::Order::Middle).show(ctx, |ui| {
            let r = Rect::from_min_size(pos2(x, y2), vec2(176.0, 252.0));
            ui.allocate_rect(r, Sense::hover());
            let o = r.min;
            if self.vec_def {
                group_box(ui.painter(), Rect::from_min_size(o, vec2(177.0, 252.0)), "Définition du vecteur");
                ui.painter().text(o + vec2(10.0, 49.0), Align2::LEFT_TOP, "Module", FontId::proportional(11.0), Color32::BLACK);
                ui.painter().text(o + vec2(143.0, 49.0), Align2::LEFT_TOP, "m.s-1", FontId::proportional(11.0), Color32::BLACK);
                let resp = ui.put(rel(o, 55.0, 46.0, 85.0, 20.0), egui::TextEdit::singleline(&mut self.vec_text));
                if resp.changed() {
                    // TextBox1_TextChanged: drop a non numeric last character
                    if !self.vec_text.is_empty() && parse_num(&self.vec_text).is_none() && self.vec_text != "-" {
                        self.vec_text.pop();
                    }
                }
                if put_btn(ui, rel(o, 72.0, 98.0, 61.0, 27.0), "Suivant >", true) {
                    self.vec_def = false;
                    match parse_num(&self.vec_text) {
                        Some(v) if self.s.n_tc < MAX_TC => {
                            let n = self.s.n_tc + 1;
                            self.s.items[n] = Item { intensite: ((v * 10000.0).round() / 10000.0) as f32, ..Default::default() };
                            self.state = 9;
                        }
                        _ => {
                            self.vec_def = true;
                            self.vec_text = "0".into();
                            self.state = 0;
                        }
                    }
                }
            } else {
                group_box(ui.painter(), r, "Tracés complémentaires");
                let tools: [(&str, f32, usize); 7] = [
                    ("Point", 19.0, 5),
                    ("Droite par 2 points", 50.0, 6),
                    ("Droite perpendiculaire", 81.0, 8),
                    ("Copie de vecteur", 115.0, 11),
                    ("Vecteur par 2 points", 148.0, 13),
                    ("Nouveau vecteur", 182.0, 12),
                    ("Cercle", 216.0, 18),
                ];
                for (t, y, st) in tools {
                    if put_btn(ui, rel(o, 33.0, y, 121.0, 28.0), t, true) {
                        if st == 18 {
                            self.state = 18;
                        } else if self.state == st {
                            self.state = 0;
                        } else {
                            self.state = st;
                            if st == 12 {
                                self.vec_def = true;
                            }
                        }
                    }
                }
            }
        });
        // scale slider
        let sy = sr.bottom() - 69.0;
        egui::Area::new(Id::new("scale")).fixed_pos(pos2(0.0, sy)).order(egui::Order::Middle).show(ctx, |ui| {
            let w = (sr.width() - 530.0).max(150.0);
            let r = Rect::from_min_size(pos2(0.0, sy), vec2(w, 45.0));
            ui.allocate_rect(Rect::from_min_size(pos2(0.0, sy), vec2(w, 47.0)), Sense::hover());
            ui.painter().rect_filled(Rect::from_min_size(pos2(0.0, sy), vec2(w, 47.0)), CornerRadius::ZERO, FORM_BG);
            ui.spacing_mut().slider_width = w - 24.0;
            let resp = ui.put(
                Rect::from_min_size(r.min + vec2(10.0, 4.0), vec2(w - 20.0, 22.0)),
                egui::Slider::new(&mut self.slider, 0..=45).show_value(false),
            );
            // tick marks like a TrackBar
            for t in 0..=45 {
                let fx = r.left() + 10.0 + 6.0 + (w - 32.0) * t as f32 / 45.0;
                ui.painter().line_segment([pos2(fx, sy + 27.0), pos2(fx, sy + 31.0)], Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)));
            }
            ui.painter().text(pos2(4.0, sy + 30.0), Align2::LEFT_TOP, "Echelle", FontId::proportional(11.0), Color32::BLACK);
            if resp.changed() {
                self.s.echelle = slider_to_t(self.slider);
            }
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        // ---- message boxes (modal)
        if let Some(m) = self.msgs.first() {
            let title = m.title.clone();
            let text = m.text.clone();
            let mut answer: Option<bool> = None;
            let yesno = matches!(m.kind, MsgKind::YesNo(_));
            egui::Window::new(title)
                .id(Id::new("msgbox"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.set_min_width(220.0);
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(&text).size(12.0));
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if yesno {
                            if ui.add(egui::Button::new("Non").min_size(vec2(75.0, 23.0))).clicked() {
                                answer = Some(false);
                            }
                            if ui.add(egui::Button::new("Oui").min_size(vec2(75.0, 23.0))).clicked() {
                                answer = Some(true);
                            }
                        } else if ui.add(egui::Button::new("OK").min_size(vec2(75.0, 23.0))).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            answer = Some(true);
                        }
                    });
                });
            if let Some(a) = answer {
                let m = self.msgs.remove(0);
                if let (true, MsgKind::YesNo(act)) = (a, m.kind) {
                    self.do_act(ctx, act);
                }
            }
        }

        // ---- Form2: data point detail
        if let Some(mut f) = self.form2.take() {
            let mut open = true;
            let tag = f.tag;
            let mut keep = true;
            egui::Window::new(format!("Détail de la donnée cinématique  : {}", tag))
                .id(Id::new("form2"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_pos(pos2(200.0, 150.0))
                .show(ctx, |ui| {
                    let (rr, _) = ui.allocate_exact_size(vec2(258.0, 300.0), Sense::hover());
                    let o = rr.min - vec2(6.0, 6.0);
                    let p = ui.painter().clone();
                    let en = !f.centre;
                    group_box(&p, rel(o, 12.0, 12.0, 114.0, 166.0), "Direction");
                    group_box(&p, rel(o, 132.0, 12.0, 114.0, 59.0), "Sens");
                    group_box(&p, rel(o, 132.0, 77.0, 114.0, 101.0), "Module");
                    group_box(&p, rel(o, 12.0, 184.0, 233.0, 50.0), "Centre de rotation");
                    group_box(&p, rel(o, 12.0, 240.0, 233.0, 51.0), "Commentaire associé");
                    let d = &mut self.s.data[tag];
                    ui.add_enabled_ui(en, |ui| {
                        let opts = [(0u8, "Inconnue", 27.0), (1, "Horizontale", 50.0), (2, "Verticale", 73.0), (3, "Inclinée", 96.0)];
                        for (k, t, y) in opts {
                            if ui.put(rel(o, 27.0, 12.0 + y, 90.0, 17.0), egui::RadioButton::new(f.dir == k, t)).clicked() && f.dir != k {
                                f.dir = k;
                                match k {
                                    0 => {
                                        d.dir = false;
                                        self.s.results[tag] = Res::default();
                                    }
                                    1 => {
                                        let px = if d.pt2bis.x == d.coords.x { d.coords.x + 50 } else { d.pt2bis.x };
                                        d.pt2 = P::new(px, d.coords.y);
                                        d.dir = true;
                                    }
                                    2 => {
                                        let py = if d.pt2bis.y == d.coords.y { d.coords.y - 50 } else { d.pt2bis.y };
                                        d.pt2 = P::new(d.coords.x, py);
                                        d.dir = true;
                                    }
                                    _ => {
                                        d.dir = true;
                                        if d.pt2 == d.coords {
                                            d.pt2 = P::new(d.coords.x + 50, d.coords.y - 50);
                                        }
                                    }
                                }
                                if k != 0 {
                                    self.s.results[tag] = if f.known { Res { connu: true, index: tag } } else { Res::default() };
                                }
                            }
                        }
                        if f.dir == 3 && put_btn(ui, rel(o, 40.0, 139.0, 62.0, 27.0), "Modifier", true) {
                            self.state = 4;
                            self.dir_tag = Some(tag);
                            keep = false;
                        }
                    });
                    let d = &mut self.s.data[tag];
                    ui.add_enabled_ui(en && f.known, |ui| {
                        if put_btn(ui, rel(o, 153.0, 31.0, 69.0, 27.0), "Changer", true) {
                            d.sens = !d.sens;
                        }
                    });
                    ui.add_enabled_ui(en, |ui| {
                        if ui.put(rel(o, 138.0, 96.0, 90.0, 17.0), egui::RadioButton::new(!f.known, "Inconnu")).clicked() && f.known {
                            f.known = false;
                            d.intensite_c = false;
                            self.s.results[tag] = Res::default();
                        }
                        if ui.put(rel(o, 138.0, 119.0, 90.0, 17.0), egui::RadioButton::new(f.known, "Connu")).clicked() && !f.known {
                            f.known = true;
                            d.intensite_c = true;
                            self.s.results[tag] = if f.dir != 0 { Res { connu: true, index: tag } } else { Res::default() };
                        }
                        if f.known {
                            let r = ui.put(rel(o, 139.0, 145.0, 69.0, 20.0), egui::TextEdit::singleline(&mut f.text));
                            ui.painter().text(o + vec2(213.0, 148.0), Align2::LEFT_TOP, "m.s-1", FontId::proportional(11.0), Color32::BLACK);
                            if r.changed() {
                                if !f.text.is_empty() && parse_num(&f.text).is_none() && f.text != "-" {
                                    f.text.pop();
                                }
                                if let Some(v) = parse_num(&f.text) {
                                    d.intensite_c = true;
                                    d.intensite = v as f32;
                                }
                            }
                        }
                    });
                    if ui.put(rel(o, 40.0, 203.0, 60.0, 17.0), egui::RadioButton::new(f.centre, "Oui")).clicked() {
                        f.centre = true;
                        d.centre = true;
                    }
                    if ui.put(rel(o, 153.0, 203.0, 60.0, 17.0), egui::RadioButton::new(!f.centre, "Non")).clicked() {
                        f.centre = false;
                        d.centre = false;
                    }
                    if ui.put(rel(o, 24.0, 259.0, 215.0, 20.0), egui::TextEdit::singleline(&mut f.comment)).changed() {
                        d.comment = f.comment.clone();
                    }
                });
            if !keep {
                self.form2_hidden = Some(f);
            } else if open {
                self.form2 = Some(f);
            }
        }

        // ---- Form3: association of a vector to an unknown speed
        if let Some(tag) = self.form3 {
            let mut close = false;
            let (l1, l2, l3, b1) = {
                let r = self.s.results[tag];
                if self.s.data[tag].centre {
                    ("Centre de rotation".to_string(), String::new(), String::new(), false)
                } else if r.connu {
                    (
                        "Donnée dans le bilan des données cinématiques initiales".to_string(),
                        String::new(),
                        format!("{} m.s-1", fmt_f32(self.s.data[r.index.min(MAX_PT)].intensite)),
                        false,
                    )
                } else if r.index == 0 {
                    ("Vecteur associé non défini".to_string(), String::new(), "??  m.s-1".to_string(), true)
                } else {
                    (
                        "Vecteur associé :".to_string(),
                        format!("V.{}", r.index),
                        format!("{}  m.s-1", fmt_f32(self.s.items[r.index.min(MAX_TC)].intensite)),
                        true,
                    )
                }
            };
            egui::Window::new(format!("Détail de la donnée cinématique  : {}", tag))
                .id(Id::new("form3"))
                .collapsible(false)
                .resizable(false)
                .default_pos(pos2(150.0, 120.0))
                .show(ctx, |ui| {
                    let (rr, _) = ui.allocate_exact_size(vec2(303.0, 92.0), Sense::hover());
                    let o = rr.min - vec2(6.0, 6.0);
                    let p = ui.painter();
                    let f = FontId::proportional(11.0);
                    let g = p.layout(l1.clone(), f.clone(), Color32::BLACK, 190.0);
                    p.galley(o + vec2(8.0, 26.0), g, Color32::BLACK);
                    p.text(o + vec2(118.0, 34.0), Align2::LEFT_TOP, &l2, f.clone(), Color32::BLACK);
                    p.text(o + vec2(89.0, 71.0), Align2::LEFT_TOP, &l3, f, Color32::BLACK);
                    ui.add_enabled_ui(b1, |ui| {
                        if put_btn(ui, rel(o, 206.0, 12.0, 91.0, 43.0), "Associer  un vecteur", true) {
                            self.state = if self.state == 17 { 0 } else { 17 };
                        }
                    });
                    if put_btn(ui, rel(o, 206.0, 62.0, 91.0, 28.0), "OK", true) {
                        close = true;
                    }
                });
            if close {
                if self.state == 17 {
                    self.state = 0;
                }
                self.form3 = self.assoc_queue.pop_front();
            }
        }

        // ---- Form5: password
        if let Some(mut t) = self.form5.take() {
            let mut open = true;
            let mut done = false;
            egui::Window::new("Mot de passe")
                .id(Id::new("form5"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let r = ui.add(egui::TextEdit::singleline(&mut t).password(true).desired_width(100.0));
                        r.request_focus();
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.add(egui::Button::new("Valider").min_size(vec2(75.0, 23.0))).clicked() || enter {
                            done = true;
                        }
                    });
                });
            if done {
                if t == self.mdp {
                    self.prof = true;
                } else {
                    self.msg("Mot de passe erronné.");
                    self.form5 = Some(t);
                }
            } else if open {
                self.form5 = Some(t);
            }
        }

        // ---- Dialog1: change password
        if let Some(mut t) = self.dialog1.take() {
            let mut res: Option<bool> = None;
            egui::Window::new("Changer le MdP")
                .id(Id::new("dialog1"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Nouveau mot de passe");
                        ui.add(egui::TextEdit::singleline(&mut t).desired_width(100.0));
                    });
                    ui.add_space(8.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if ui.add(egui::Button::new("Annuler").min_size(vec2(67.0, 23.0))).clicked() {
                            res = Some(false);
                        }
                        if ui.add(egui::Button::new("OK").min_size(vec2(67.0, 23.0))).clicked() {
                            res = Some(true);
                        }
                    });
                });
            match res {
                Some(true) => {
                    self.mdp = t;
                    let p = settings_path();
                    if let Some(d) = p.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = std::fs::write(p, &self.mdp);
                }
                Some(false) => {}
                None => self.dialog1 = Some(t),
            }
        }

        // ---- Form6: print options
        if let Some((mut c1, mut c3, c3_enabled)) = self.form6.take() {
            let mut open = true;
            let mut go = false;
            egui::Window::new("Paramètre d'impression")
                .id(Id::new("form6"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.add_space(6.0);
                    ui.checkbox(&mut c1, "Tracés de l'exercice à l'écran");
                    ui.add_enabled(c3_enabled, egui::Checkbox::new(&mut c3, "Bilan du corrigé"));
                    ui.add_space(6.0);
                    ui.vertical_centered(|ui| {
                        if ui.add(egui::Button::new("Suivant >>>").min_size(vec2(140.0, 28.0))).clicked() {
                            go = true;
                        }
                    });
                });
            if go {
                self.print = Some(PrintJob { frames: 0, drawing: c1, report: c3 });
            } else if open {
                self.form6 = Some((c1, c3, c3_enabled));
            }
        }

        // ---- Form8: picture layout
        if self.form8.is_some() {
            let mut close = false;
            let mut changed = false;
            let zoom_ok = self.form8.as_ref().map(|f| f.zoom_ok).unwrap_or(false);
            let pic_size = self.pic.as_ref().map(|p| p.2).unwrap_or([100, 100]);
            egui::Window::new("Image")
                .id(Id::new("form8"))
                .collapsible(false)
                .resizable(false)
                .default_pos(pos2(420.0, 120.0))
                .show(ctx, |ui| {
                    let (rr, _) = ui.allocate_exact_size(vec2(178.0, 200.0), Sense::hover());
                    let o = rr.min - vec2(6.0, 6.0);
                    let mut h = self.s.hscroll;
                    let mut v = self.s.vscroll;
                    ui.spacing_mut().slider_width = 100.0;
                    if ui.put(rel(o, 49.0, 12.0, 100.0, 20.0), egui::Slider::new(&mut h, 500..=1000).show_value(false)).changed() {
                        changed = true;
                    }
                    if ui.put(rel(o, 14.0, 44.0, 26.0, 100.0), egui::Slider::new(&mut v, 1000..=500).vertical().show_value(false)).changed() {
                        changed = true;
                    }
                    self.s.hscroll = h;
                    self.s.vscroll = v;
                    // preview: the screen area (PictureBox1) and the picture position (PictureBox2) at 1/20
                    let pb1 = rel(o, 49.0, 44.0, 100.0, 100.0);
                    let p = ui.painter();
                    p.rect_filled(pb1, CornerRadius::ZERO, Color32::WHITE);
                    p.rect_stroke(pb1, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::GRAY), StrokeKind::Inside);
                    let z = 1.0 + self.s.zoom as f32 / 20.0;
                    let pb2 = Rect::from_min_size(
                        pb1.min + vec2((self.s.hscroll - 500) as f32 / 20.0, (self.s.vscroll - 500) as f32 / 20.0),
                        vec2(pic_size[0] as f32 / 20.0 * z, pic_size[1] as f32 / 20.0 * z),
                    );
                    p.rect_filled(pb2.intersect(pb1), CornerRadius::ZERO, Color32::from_rgb(120, 160, 210));
                    draw_icon(p, o.to_vec2().to_pos2() + vec2(51.0, 175.0), Icon::Zoom);
                    ui.add_enabled_ui(zoom_ok, |ui| {
                        if put_btn(ui, rel(o, 69.0, 163.0, 31.0, 23.0), "-", true) {
                            self.s.zoom -= 1;
                            changed = true;
                        }
                        if put_btn(ui, rel(o, 101.0, 163.0, 31.0, 23.0), "+", true) {
                            self.s.zoom += 1;
                            changed = true;
                        }
                    });
                    if put_btn(ui, rel(o, 136.0, 163.0, 42.0, 23.0), "OK", true) {
                        close = true;
                    }
                });
            if changed {
                self.recalc_trace();
            }
            if close {
                self.form8 = None;
                self.possec = true;
            }
        }

        // ---- colour of a construction item
        if let Some((i, mut c)) = self.color_edit.take() {
            let mut res: Option<bool> = None;
            egui::Window::new("Couleur")
                .id(Id::new("color"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    egui::widgets::color_picker::color_picker_color32(ui, &mut c, egui::widgets::color_picker::Alpha::Opaque);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("OK").min_size(vec2(75.0, 23.0))).clicked() {
                            res = Some(true);
                        }
                        if ui.add(egui::Button::new("Annuler").min_size(vec2(75.0, 23.0))).clicked() {
                            res = Some(false);
                        }
                    });
                });
            match res {
                Some(true) => {
                    if i <= self.s.n_tc {
                        self.s.items[i].color = c;
                    }
                }
                Some(false) => {}
                None => self.color_edit = Some((i, c)),
            }
        }
    }

    fn picture(&self) -> Option<Picture> {
        self.pic.as_ref().map(|(_, t, sz)| Picture { tex: t.id(), size: *sz })
    }

    fn canvas(&mut self, ctx: &egui::Context, capture: bool) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::WHITE)).show(ctx, |ui| {
            let full = ctx.screen_rect();
            let rect = ui.max_rect();
            let resp = ui.allocate_rect(rect, Sense::click_and_drag());
            paint::update_tips(&mut self.s);
            let painter = ui.painter_at(full.intersect(rect));
            let view = View { offset: vec2(0.0, 0.0), scale: 1.0 };
            let ov = Overlay { accro1: self.accro1, accro2: self.accro2 };
            let pic = self.picture();
            if !capture || self.print.as_ref().map(|p| p.drawing).unwrap_or(true) {
                paint::draw_scene(&painter, &view, &self.s, pic.as_ref(), &ov);
            }
            if capture {
                return;
            }
            // ---- mouse
            let modal = self.modal_open();
            let (pos, pl, pr, rl, rr, dbl, any_down) = ctx.input(|i| {
                (
                    i.pointer.latest_pos(),
                    i.pointer.button_pressed(egui::PointerButton::Primary),
                    i.pointer.button_pressed(egui::PointerButton::Secondary),
                    i.pointer.button_released(egui::PointerButton::Primary),
                    i.pointer.button_released(egui::PointerButton::Secondary),
                    i.pointer.button_double_clicked(egui::PointerButton::Primary),
                    i.pointer.any_down(),
                )
            });
            if modal {
                self.press_on_canvas = false;
                return;
            }
            let hovered = resp.hovered() || (self.state == 3 && any_down);
            if let Some(p) = pos {
                let m = P::new(p.x.round() as i32, p.y.round() as i32);
                if hovered && Some(m) != self.last_mouse {
                    self.last_mouse = Some(m);
                    self.on_move(m);
                }
                if pl && resp.hovered() {
                    self.press_on_canvas = true;
                    self.on_down(m, true);
                }
                if pr && resp.hovered() {
                    self.on_down(m, false);
                }
                if rl {
                    let was = self.press_on_canvas;
                    self.press_on_canvas = false;
                    self.on_up();
                    if was && resp.hovered() {
                        if dbl {
                            self.on_double(m);
                        } else {
                            self.on_click(m, true);
                        }
                    }
                }
                if rr && resp.hovered() {
                    self.on_click(m, false);
                }
            }
            // Delete key on the tree selection
            if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
                if let Some(n) = self.tree_sel {
                    self.tree_delete(n);
                }
            }
        });
    }

    /// ZoomCurseurToolStripMenuItem_Click (0x060000fb) / Button12_Click (0x060000f7): start LoupeCurseur.exe,
    /// which sits in the same folder as the program.
    fn zoom_curseur(&mut self) {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let exe = dir.join("LoupeCurseur.exe");
        if !exe.exists() {
            self.msg(&format!("LoupeCurseur.exe est introuvable dans le dossier :
{}", dir.display()));
            return;
        }
        match std::process::Command::new(&exe).current_dir(&dir).spawn() {
            Ok(child) => self.ploupe = Some(child),
            Err(_) => self.msg("Impossible de lancer LoupeCurseur.exe."),
        }
    }

    #[allow(dead_code)]
    fn loupe_window(&mut self, ctx: &egui::Context) {
        if !self.loupe {
            return;
        }
        let mut open = true;
        let m = self.last_mouse.unwrap_or(P::new(300, 300));
        let pic = self.picture();
        let ov = Overlay { accro1: self.accro1, accro2: self.accro2 };
        egui::Window::new("Zoom du Curseur")
            .id(Id::new("loupe"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_pos(pos2(420.0, 60.0))
            .show(ctx, |ui| {
                let mut z = self.loupe_zoom;
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new("-").min_size(vec2(30.0, 20.0))).clicked() {
                        z = (z - 1.0).max(1.0);
                    }
                    if ui.add(egui::Button::new("+").min_size(vec2(30.0, 20.0))).clicked() {
                        z = (z + 1.0).min(10.0);
                    }
                    ui.label(format!("x{}", z));
                });
                let (r, _) = ui.allocate_exact_size(vec2(180.0, 180.0), Sense::hover());
                let p = ui.painter_at(r);
                p.rect_filled(r, CornerRadius::ZERO, Color32::WHITE);
                let sc = z;
                self.loupe_zoom = z;
                let view = View { offset: r.center().to_vec2() - vec2(m.x as f32, m.y as f32) * sc, scale: sc };
                paint::draw_scene(&p, &view, &self.s, pic.as_ref(), &ov);
                p.line_segment([r.center() - vec2(8.0, 0.0), r.center() + vec2(8.0, 0.0)], Stroke::new(1.0_f32, Color32::from_rgb(0, 160, 0)));
                p.line_segment([r.center() - vec2(0.0, 8.0), r.center() + vec2(0.0, 8.0)], Stroke::new(1.0_f32, Color32::from_rgb(0, 160, 0)));
                p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::GRAY), StrokeKind::Inside);
            });
        self.loupe = open;
    }

    fn print_report(&self, png: &[u8], with_report: bool) {
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(png);
        let date = chrono::Local::now().format("%d/%m/%Y").to_string();
        // PrintDocument1_PrintPage (VA 0x43d9ec): the page uses the screen coordinates of the drawing; the header
        // is drawn at x 10, y = zoomed picture height + (V - 500) (y 10 without a picture), Arial 12 bold italic.
        // With "Bilan du corrigé" the original runs comparaison() but never draws its text on the page.
        if with_report {
            let c = self.corr.clone().unwrap_or_default();
            let _ = compare(&self.s, &c);
        }
        let header_y = match &self.pic {
            Some((_, _, sz)) => {
                (sz[1] as f64 + sz[1] as f64 * self.s.zoom as f64 / 20.0).round() as i32 + (self.s.vscroll - 500)
            }
            None => 10,
        };
        let html = format!(
            "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Cinématique graphique</title><style>@page{{margin:0}}body{{margin:0}}#pg{{position:relative}}#d{{position:absolute;left:0;top:24px}}#h{{position:absolute;left:10px;top:{}px;font:italic bold 16px Arial,sans-serif;white-space:pre}}</style></head><body onload=\"window.print()\"><div id=\"pg\"><img id=\"d\" src=\"data:image/png;base64,{}\"><div id=\"h\">CINEMATIQUE GRAPHIQUE                le {}</div></div></body></html>",
            header_y,
            b64,
            date
        );
        let path = std::env::temp_dir().join("cinegraph_impression.html");
        if std::fs::write(&path, html).is_ok() {
            #[cfg(target_os = "windows")]
            {
                let _ = std::process::Command::new("cmd").args(["/C", "start", "", &path.to_string_lossy()]).spawn();
            }
            #[cfg(target_os = "macos")]
            {
                let _ = std::process::Command::new("open").arg(&path).spawn();
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
            }
        }
    }

    fn handle_screenshots(&mut self, ctx: &egui::Context) {
        let mut got: Option<std::sync::Arc<egui::ColorImage>> = None;
        ctx.input(|i| {
            for e in &i.raw.events {
                if let egui::Event::Screenshot { image, .. } = e {
                    got = Some(image.clone());
                }
            }
        });
        let Some(img) = got else { return };
        let ppp = ctx.pixels_per_point();
        match self.shot_pending.take() {
            Some(ShotFor::Cli) => {
                if let Some(path) = &self.shot_path {
                    let [w, h] = img.size;
                    let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
                    if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                        if let Some(d) = std::path::Path::new(path).parent() {
                            if !d.as_os_str().is_empty() {
                                let _ = std::fs::create_dir_all(d);
                            }
                        }
                        let _ = buf.save(path);
                    }
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(ShotFor::Print) => {
                let job = self.print.take();
                let [w, h] = img.size;
                let sr = ctx.screen_rect();
                let top = (24.0 * ppp) as usize;
                let bottom = (((sr.bottom() - 22.0) * ppp) as usize).min(h);
                let cw = w;
                let mut bytes = Vec::with_capacity(cw * (bottom - top) * 4);
                for y in top..bottom {
                    for x in 0..cw {
                        bytes.extend_from_slice(&img.pixels[y * w + x].to_srgba_unmultiplied());
                    }
                }
                let mut png = Vec::new();
                if let Some(buf) = image::RgbaImage::from_raw(cw as u32, (bottom - top) as u32, bytes) {
                    let _ = buf.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png);
                }
                if let Some(j) = job {
                    self.print_report(&png, j.report);
                }
            }
            None => {}
        }
    }
}

impl eframe::App for App {
    /// Form1_FormClosing: the magnifier started by the program is closed with it.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(mut c) = self.ploupe.take() {
            let _ = c.kill();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_screenshots(ctx);
        let capture = self.print.is_some();
        self.menus(ctx);
        egui::TopBottomPanel::bottom("status")
            .exact_height(22.0)
            .frame(egui::Frame::new().fill(FORM_BG).inner_margin(egui::Margin::symmetric(4, 3)))
            .show(ctx, |ui| {
                ui.label(ETAT[self.state]);
            });
        self.canvas(ctx, capture);
        if !capture {
            self.side_panels(ctx);
            self.dialogs(ctx);
        } else if let Some(j) = &mut self.print {
            j.frames += 1;
            if j.frames == 3 && self.shot_pending.is_none() {
                self.shot_pending = Some(ShotFor::Print);
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            ctx.request_repaint();
        }
        if self.shot_path.is_some() {
            self.frames += 1;
            if self.frames == 120 && self.shot_pending.is_none() {
                self.shot_pending = Some(ShotFor::Cli);
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            ctx.request_repaint();
        }
    }
}
