//! Drawing of the study (picture, data points, constructions), following MECHANICS.md "Drawing".

use crate::model::*;
use egui::{pos2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

pub const BROWN: Color32 = Color32::from_rgb(165, 42, 42);
pub const BLUE: Color32 = Color32::from_rgb(0, 0, 255);
pub const RED: Color32 = Color32::from_rgb(255, 0, 0);
pub const GREEN: Color32 = Color32::from_rgb(0, 128, 0);

/// Form pixel -> screen point transform: screen = offset + p * scale.
#[derive(Clone, Copy)]
pub struct View {
    pub offset: Vec2,
    pub scale: f32,
}
impl View {
    pub fn pt(&self, x: f64, y: f64) -> Pos2 {
        pos2(self.offset.x + x as f32 * self.scale, self.offset.y + y as f32 * self.scale)
    }
    pub fn p(&self, p: P) -> Pos2 {
        self.pt(p.x as f64, p.y as f64)
    }
}

pub struct Overlay {
    pub accro1: Option<P>,
    pub accro2: Option<P>,
}

pub struct Picture {
    pub tex: egui::TextureId,
    pub size: [usize; 2],
}

/// Compute arrow tips ("PtExt") of known velocities and vectors, as the drawing does.
pub fn update_tips(s: &mut Study) {
    let k = px_per_ms(s.echelle);
    for i in 1..=s.n_pt {
        let d = &mut s.data[i];
        if d.intensite_c && !d.centre && d.dir && d.intensite != 0.0 {
            let sign = if d.sens { -1.0 } else { 1.0 };
            if let Some((x, y)) = arrow_tip(d.coords, d.pt2, sign, d.intensite as f64, k) {
                d.pt_ext = P::new(x.round() as i32, y.round() as i32);
            }
        }
    }
    for i in 1..=s.n_tc {
        let t = &mut s.items[i];
        if t.kind == 4 && t.intensite != 0.0 {
            if let Some((x, y)) = arrow_tip(t.coords, t.pt2, 1.0, t.intensite as f64, k) {
                t.pt_ext = P::new(x.round() as i32, y.round() as i32);
            }
        }
    }
}

fn seg(p: &Painter, v: &View, x1: f64, y1: f64, x2: f64, y2: f64, st: Stroke) {
    p.line_segment([v.pt(x1, y1), v.pt(x2, y2)], st);
}

fn cross(p: &Painter, v: &View, c: P, r: i32, col: Color32) {
    let st = Stroke::new(1.0 * v.scale.max(1.0).min(1.0), col);
    seg(p, v, (c.x - r) as f64, c.y as f64, (c.x + r) as f64, c.y as f64, st);
    seg(p, v, c.x as f64, (c.y + r) as f64, c.x as f64, (c.y - r) as f64, st);
}

/// The red (or green) "double cross" used for selection and snap markers.
fn dbl_cross(p: &Painter, v: &View, c: P, r: i32, col: Color32) {
    let st = Stroke::new(1.0_f32, col);
    let (x, y) = (c.x as f64, c.y as f64);
    let r = r as f64;
    seg(p, v, x - r, y + 1.0, x + r, y + 1.0, st);
    seg(p, v, x + 1.0, y + r, x + 1.0, y - r, st);
    seg(p, v, x - r, y - 1.0, x + r, y - 1.0, st);
    seg(p, v, x - 1.0, y + r, x - 1.0, y - r, st);
}

/// Clip the infinite line through a (direction to b) to the rectangle.
fn clip_line(a: Pos2, b: Pos2, r: Rect) -> Option<(Pos2, Pos2)> {
    let d = b - a;
    if d.length() < 1e-9 {
        return None;
    }
    let mut t0 = f32::NEG_INFINITY;
    let mut t1 = f32::INFINITY;
    for (p, q) in [
        (-d.x, a.x - r.min.x),
        (d.x, r.max.x - a.x),
        (-d.y, a.y - r.min.y),
        (d.y, r.max.y - a.y),
    ] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if t0 > t1 {
        return None;
    }
    Some((a + d * t0, a + d * t1))
}

fn infinite_line(p: &Painter, v: &View, a: P, b: P, st: Stroke, dashed: bool) {
    let clip = p.clip_rect();
    if let Some((s, e)) = clip_line(v.p(a), v.p(b), clip) {
        if dashed {
            p.extend(Shape::dashed_line(&[s, e], st, 3.0 * v.scale, 1.0 * v.scale));
        } else {
            p.line_segment([s, e], st);
        }
    }
}

fn arrow(p: &Painter, v: &View, o: P, tip: (f64, f64), st: Stroke) {
    let a = v.p(o);
    let t = v.pt(tip.0, tip.1);
    p.line_segment([t, a], st);
    let dx = tip.0 - o.x as f64;
    let dy = tip.1 - o.y as f64;
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-9 {
        return;
    }
    let (ux, uy) = (dx / l, dy / l);
    for s in [1.0f64, -1.0] {
        let ang = s * std::f64::consts::FRAC_PI_4;
        let (c, sn) = (ang.cos(), ang.sin());
        let rx = ux * c - uy * sn;
        let ry = ux * sn + uy * c;
        p.line_segment([t, v.pt(tip.0 - rx * 10.0, tip.1 - ry * 10.0)], st);
    }
}

pub fn label_font(v: &View) -> FontId {
    FontId::proportional(11.0 * v.scale)
}

pub fn draw_scene(p: &Painter, v: &View, s: &Study, pic: Option<&Picture>, ov: &Overlay) {
    // picture
    if let Some(pic) = pic {
        let z = 1.0 + s.zoom as f64 / 20.0;
        let x = (s.hscroll - 500) as f64;
        let y = 30.0 + (s.vscroll - 500) as f64;
        let w = (pic.size[0] as f64 * z).round();
        let h = (pic.size[1] as f64 * z).round();
        let r = Rect::from_min_max(v.pt(x, y), v.pt(x + w, y + h));
        p.image(pic.tex, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    let k = px_per_ms(s.echelle);
    let font = label_font(v);

    // data points
    for i in 1..=s.n_pt {
        let d = &s.data[i];
        if d.check_pt {
            dbl_cross(p, v, d.coords, 7, RED);
        }
        cross(p, v, d.coords, 10, BLUE);
        if d.centre {
            p.circle_stroke(v.p(d.coords), 6.0 * v.scale, Stroke::new(1.0_f32, BLUE));
        }
        if d.dir && !d.intensite_c && !d.centre {
            infinite_line(p, v, d.coords, d.pt2, Stroke::new(1.0_f32, BLUE), false);
        }
        let mut txt = if d.centre {
            format!("\nCentre.{} {}", i, d.comment)
        } else {
            format!("Vitesse.{} {}", i, d.comment)
        };
        if !d.centre && d.intensite_c && d.dir && d.intensite != 0.0 {
            txt.push_str(&format!("\n{} m.s-1", fmt_f32(d.intensite)));
        }
        p.text(v.p(d.coords), Align2::LEFT_TOP, txt, font.clone(), BROWN);
        if d.intensite_c && !d.centre && d.dir && d.intensite != 0.0 {
            let sign = if d.sens { -1.0 } else { 1.0 };
            if let Some(tip) = arrow_tip(d.coords, d.pt2, sign, d.intensite as f64, k) {
                arrow(p, v, d.coords, tip, Stroke::new(3.0 * v.scale, BROWN));
            }
        }
    }

    // construction items
    for i in 1..=s.n_tc {
        let t = &s.items[i];
        let st = Stroke::new(1.0_f32, t.color);
        match t.kind {
            1 => {
                if t.check_pt {
                    dbl_cross(p, v, t.coords, 7, RED);
                }
                cross(p, v, t.coords, 10, t.color);
            }
            2 => {
                infinite_line(p, v, t.coords, t.pt2, st, true);
                cross(p, v, t.coords, 5, t.color);
                if t.check_pt {
                    dbl_cross(p, v, t.coords, 2, RED);
                }
            }
            3 => {
                let r = (((t.coords.x - t.pt2.x) as f64).powi(2) + ((t.coords.y - t.pt2.y) as f64).powi(2)).sqrt();
                let c = v.p(t.coords);
                let n = ((r * v.scale as f64) as usize).clamp(24, 720);
                let pts: Vec<Pos2> = (0..=n)
                    .map(|j| {
                        let a = j as f64 / n as f64 * std::f64::consts::TAU;
                        c + egui::vec2((a.cos() * r) as f32, (a.sin() * r) as f32) * v.scale
                    })
                    .collect();
                if r > 0.5 {
                    p.extend(Shape::dashed_line(&pts, st, 3.0 * v.scale, 1.0 * v.scale));
                }
                cross(p, v, t.coords, 5, t.color);
                if t.check_pt {
                    dbl_cross(p, v, t.coords, 2, RED);
                }
            }
            4 => {
                if t.intensite != 0.0 {
                    if let Some(tip) = arrow_tip(t.coords, t.pt2, 1.0, t.intensite as f64, k) {
                        arrow(p, v, t.coords, tip, st);
                    }
                    cross(p, v, t.coords, 5, t.color);
                    if t.check_pt {
                        dbl_cross(p, v, t.coords, 2, RED);
                    }
                    let mut assoc = None;
                    for (j, r) in s.results.iter().enumerate().take(MAX_PT + 1) {
                        if !r.connu && r.index == i {
                            assoc = Some(j);
                            break;
                        }
                    }
                    let txt = match assoc {
                        Some(j) => format!("Vitesse.{}\n{} m.s-1", j, fmt_f32(t.intensite)),
                        None => format!("\n{} m.s-1", fmt_f32(t.intensite)),
                    };
                    p.text(v.p(t.coords), Align2::LEFT_TOP, txt, font.clone(), BROWN);
                }
            }
            _ => {}
        }
    }

    if let Some(a) = ov.accro1 {
        dbl_cross(p, v, a, 2, GREEN);
    }
    if let Some(a) = ov.accro2 {
        dbl_cross(p, v, a, 2, GREEN);
    }
}
