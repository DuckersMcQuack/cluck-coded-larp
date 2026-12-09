//! The title's first-person view, which no control of its reaches
//! (`larp_game::hooks::FirstPerson`): the settings' `first_person`, its
//! row of the menu, or F7.
//!
//! The title's own test for that view is true when its view mode is 2; its
//! camera selector then picks the first-person camera. While the option is
//! on, the mode is kept at 2 from the selector's entry ([`selecting`]),
//! which runs on the title's camera thread; switched off, the value found
//! there is put back. A short black cut, as when the title changes view.
//! The hook: `apps/larp` `hooks.rs` `first_person`.

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub(crate) mod svg;

const FIRST_PERSON: u32 = 2;

static ON: AtomicBool = AtomicBool::new(false);
/// The mode is ours, and what the title's was.
static HELD: AtomicBool = AtomicBool::new(false);
static SAVED: AtomicU32 = AtomicU32::new(0);

/// The option's value (`crate::settings`).
pub fn set(on: bool) {
    ON.store(on, Ordering::Release);
    crosshair_now();
}

/// The crosshair larp draws in this view, where the title shows no reticle
/// (`first_person_crosshair`): 0 never, 1 while aiming, 2 always.
static CROSSHAIR: AtomicU32 = AtomicU32::new(1);
/// The aim (LT, or the key or mouse button standing in for it) is held.
static AIMING: AtomicBool = AtomicBool::new(false);
/// The crosshair shows (what was last asked of the overlay).
static SHOWING: AtomicBool = AtomicBool::new(false);

/// The crosshair option's value (`crate::settings`).
pub fn set_crosshair(mode: u32) {
    CROSSHAIR.store(mode.min(2), Ordering::Release);
    crosshair_now();
}

/// Whether the aim is held, at each poll of the inputs (`crate::modules::gameinput`).
pub fn aiming(held: bool) {
    if AIMING.swap(held, Ordering::AcqRel) != held {
        crosshair_now();
    }
}

/// Shows or hides the crosshair for the option, the view and the aim as they are now.
fn crosshair_now() {
    let want = on()
        && match CROSSHAIR.load(Ordering::Acquire) {
            2 => true,
            1 => AIMING.load(Ordering::Acquire),
            _ => false,
        };
    if SHOWING.swap(want, Ordering::AcqRel) == want {
        return;
    }
    if want {
        larp_gpu::overlay::show_center(std::sync::Arc::new(paint_crosshair));
    } else {
        larp_gpu::overlay::hide_center();
    }
}

/// The crosshair's shape (`first_person_reticle`), as the setting's values.
static RETICLE: AtomicU32 = AtomicU32::new(0);

/// How many reticle shapes there are ([`parts`]).
pub const RETICLES: u32 = 19;

/// The reticle option's value (`crate::settings`): 0 dashes, 1 dot, 2 cross, 3 cross and
/// dot, 4 circle, 5 circle and dot, 6 chevron, 7 small dot, 8 plus, 9 X, 10 X and dot,
/// 11 dashes and dot, 12 circle and cross, 13 brackets, 14 square, 15 diamond,
/// 16 triangle, 17 dotted circle, 18 chevron and dot.
/// The shapes are the `crosshairs\\` folder's files ([`own`]), else the built-ins.
pub fn set_reticle(shape: u32) {
    let shape = shape.min(count() - 1);
    if RETICLE.swap(shape, Ordering::AcqRel) != shape && SHOWING.load(Ordering::Acquire) {
        // Painted anew with the new shape.
        larp_gpu::overlay::show_center(std::sync::Arc::new(paint_crosshair));
    }
}

/// The reticles of the `crosshairs\\` folder ([`svg::load`]); empty: the built-ins.
static OWN: Mutex<Option<Arc<Vec<svg::Reticle>>>> = Mutex::new(None);

/// The folder's reticles as last read (read the first time asked).
pub(crate) fn own() -> Arc<Vec<svg::Reticle>> {
    if let Some(own) = OWN.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return own;
    }
    rescan();
    OWN.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// Reads the folder again (the menu opening, the picker opening): files added,
/// removed or changed since show at once. A crosshair on screen is painted anew.
pub(crate) fn rescan() {
    let own = if cfg!(test) {
        Vec::new()
    } else if let Some(dir) = svg::folder() {
        let names: Vec<&str> = builtin_setting().choices.iter().map(|c| c.text).collect();
        svg::seed(&dir, &names);
        let own = svg::load(&dir, &names);
        if own.is_empty() {
            tracing::warn!("crosshairs: none read from {}, the built-in shapes are used", dir.display());
        } else {
            tracing::debug!("crosshairs: {} from {}", own.len(), dir.display());
        }
        own
    } else {
        Vec::new()
    };
    *OWN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(own));
    if SHOWING.load(Ordering::Acquire) {
        larp_gpu::overlay::show_center(Arc::new(paint_crosshair));
    }
}

fn builtin_setting() -> &'static larp_game::settings::Setting {
    larp_game::settings::SETTINGS.iter().find(|s| s.key == "first_person_reticle").expect("the reticle row")
}

/// The reticle row with the folder's files as its choices (by file name, in
/// [`own`]'s order); the built-in row when there are none. Made anew (and kept)
/// when the names change.
pub(crate) fn reticle_setting() -> &'static larp_game::settings::Setting {
    type Row = (Vec<String>, &'static larp_game::settings::Setting);
    static ROW: Mutex<Option<Row>> = Mutex::new(None);
    let base = builtin_setting();
    let own = own();
    if own.is_empty() {
        return base;
    }
    let names: Vec<String> = own.iter().map(|r| r.name.clone()).collect();
    let mut row = ROW.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((n, def)) = row.as_ref()
        && *n == names
    {
        return def;
    }
    let choices: Vec<larp_game::settings::Choice> = names
        .iter()
        .enumerate()
        .map(|(i, n)| larp_game::settings::Choice {
            text: Box::leak(n.clone().into_boxed_str()),
            value: i as f64,
        })
        .collect();
    let about = "The shape of that crosshair: the SVG files of larp\\crosshairs\\. Add, edit or remove them; the list is read again each time the menu opens.";
    let def: &'static larp_game::settings::Setting = Box::leak(Box::new(larp_game::settings::Setting {
        choices: Box::leak(choices.into_boxed_slice()),
        about,
        ..*base
    }));
    *row = Some((names, def));
    def
}

/// A part of a reticle, in pixels from the middle (y down).
#[derive(Clone, Debug)]
pub(crate) enum Part {
    /// A filled disc.
    Disc(f32),
    /// A line from one point to another, of a width.
    Line([f32; 2], [f32; 2], f32),
    /// A ring of a radius and a width.
    Ring(f32, f32),
    /// A filled disc away from the middle: its centre and radius.
    Dot([f32; 2], f32),
    /// A ring away from the middle: its centre, radius and width.
    RingAt([f32; 2], f32, f32),
    /// A filled polygon (even-odd).
    Fill(Vec<[f32; 2]>),
}

impl Part {
    /// How far `p` is outside the part (negative inside).
    pub(crate) fn distance(&self, p: [f32; 2]) -> f32 {
        let len = |v: [f32; 2]| (v[0] * v[0] + v[1] * v[1]).sqrt();
        let seg = |a: [f32; 2], b: [f32; 2]| {
            let (ab, ap) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let d = ab[0] * ab[0] + ab[1] * ab[1];
            let t = if d > 0.0 { ((ap[0] * ab[0] + ap[1] * ab[1]) / d).clamp(0.0, 1.0) } else { 0.0 };
            len([ap[0] - ab[0] * t, ap[1] - ab[1] * t])
        };
        match *self {
            Part::RingAt(c, r, w) => (len([p[0] - c[0], p[1] - c[1]]) - r).abs() - w / 2.0,
            Part::Fill(ref pts) => {
                let mut inside = false;
                let mut d = f32::INFINITY;
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    d = d.min(seg(a, b));
                    if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                        inside = !inside;
                    }
                }
                if inside { -d } else { d }
            }
            Part::Disc(r) => len(p) - r,
            Part::Dot(c, r) => len([p[0] - c[0], p[1] - c[1]]) - r,
            Part::Ring(r, w) => (len(p) - r).abs() - w / 2.0,
            Part::Line(a, b, w) => seg(a, b) - w / 2.0,
        }
    }
}

/// The parts of a shape for an output `height` pixels high.
/// How many reticles there are: the folder's files, else the built-ins.
pub(crate) fn count() -> u32 {
    let own = own();
    if own.is_empty() { RETICLES } else { own.len() as u32 }
}

/// The parts of reticle `shape` ([`own`]'s, else a built-in) for an output `height` pixels high.
pub(crate) fn parts(shape: u32, height: u32) -> Vec<Part> {
    let u = height as f32 / 1440.0; // 1 at 1440p
    let own = own();
    if own.is_empty() {
        return builtin_parts(shape, height);
    }
    if let Some(r) = own.get(shape as usize).or(own.first()) {
        let at = |p: [f32; 2]| [p[0] * u, p[1] * u];
        let wd = |w: f32| (w * u).max(1.0);
        return r
            .parts
            .iter()
            .map(|p| match p {
                Part::Line(a, b, w) => Part::Line(at(*a), at(*b), wd(*w)),
                Part::Dot(c, r) => Part::Dot(at(*c), (r * u).max(0.75)),
                Part::RingAt(c, r, w) => Part::RingAt(at(*c), r * u, wd(*w)),
                Part::Disc(r) => Part::Disc(r * u),
                Part::Ring(r, w) => Part::Ring(r * u, wd(*w)),
                Part::Fill(pts) => Part::Fill(pts.iter().map(|q| at(*q)).collect()),
            })
            .collect();
    }
    builtin_parts(shape, height)
}

/// The built-in shapes (the folder's first contents, and its stand-in).
pub(crate) fn builtin_parts(shape: u32, height: u32) -> Vec<Part> {
    let u = height as f32 / 1440.0; // 1 at 1440p
    let w = (2.0 * u).max(1.5); // line width
    let dot = Part::Disc((3.6 * u).max(2.0));
    let (gap, dash) = (7.0 * u, 11.0 * u);
    let cross = || {
        vec![
            Part::Line([-gap - dash, 0.0], [-gap, 0.0], w),
            Part::Line([gap, 0.0], [gap + dash, 0.0], w),
            Part::Line([0.0, -gap - dash], [0.0, -gap], w),
            Part::Line([0.0, gap], [0.0, gap + dash], w),
        ]
    };
    let small = || Part::Disc((1.8 * u).max(1.2));
    let chevron = || {
        vec![
            Part::Line([-10.0 * u, 8.0 * u], [0.0, 0.0], w),
            Part::Line([0.0, 0.0], [10.0 * u, 8.0 * u], w),
        ]
    };
    // Diagonal, with the same gap as the cross.
    let x = || {
        let (a, b) = (gap * 0.75, (gap + dash) * 0.75);
        [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .into_iter()
            .map(|(sx, sy)| Part::Line([sx * a, sy * a], [sx * b, sy * b], w))
            .collect::<Vec<_>>()
    };
    // Closed outline through the points (in 1440p pixels).
    let polygon = |pts: &[[f32; 2]]| {
        (0..pts.len())
            .map(|i| {
                let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
                Part::Line([p[0] * u, p[1] * u], [q[0] * u, q[1] * u], w)
            })
            .collect::<Vec<_>>()
    };
    match shape {
        // Two beside the middle and one below it, as the title's own reticle.
        0 => vec![
            Part::Line([-gap - dash, 0.0], [-gap, 0.0], w),
            Part::Line([gap, 0.0], [gap + dash, 0.0], w),
            Part::Line([0.0, gap], [0.0, gap + dash], w),
        ],
        1 => vec![dot],
        2 => cross(),
        3 => {
            let mut c = cross();
            c.push(small());
            c
        }
        4 => vec![Part::Ring(13.0 * u, w)],
        5 => vec![Part::Ring(13.0 * u, w), small()],
        6 => chevron(),
        7 => vec![small()],
        // A closed plus, no gap in the middle.
        8 => vec![
            Part::Line([-12.0 * u, 0.0], [12.0 * u, 0.0], w),
            Part::Line([0.0, -12.0 * u], [0.0, 12.0 * u], w),
        ],
        9 => x(),
        10 => {
            let mut c = x();
            c.push(small());
            c
        }
        11 => vec![
            Part::Line([-gap - dash, 0.0], [-gap, 0.0], w),
            Part::Line([gap, 0.0], [gap + dash, 0.0], w),
            Part::Line([0.0, gap], [0.0, gap + dash], w),
            small(),
        ],
        // A circle with ticks across it at the four sides.
        12 => {
            let r = 13.0 * u;
            vec![
                Part::Ring(r, w),
                Part::Line([-r - 5.0 * u, 0.0], [-r + 5.0 * u, 0.0], w),
                Part::Line([r - 5.0 * u, 0.0], [r + 5.0 * u, 0.0], w),
                Part::Line([0.0, -r - 5.0 * u], [0.0, -r + 5.0 * u], w),
                Part::Line([0.0, r - 5.0 * u], [0.0, r + 5.0 * u], w),
            ]
        }
        // [ ] around the middle.
        13 => {
            let (x, h, lip) = (14.0 * u, 9.0 * u, 4.0 * u);
            let mut v = Vec::new();
            for s in [-1.0f32, 1.0] {
                v.push(Part::Line([s * x, -h], [s * x, h], w));
                v.push(Part::Line([s * x, -h], [s * (x - lip), -h], w));
                v.push(Part::Line([s * x, h], [s * (x - lip), h], w));
            }
            v
        }
        14 => polygon(&[[-9.0, -9.0], [9.0, -9.0], [9.0, 9.0], [-9.0, 9.0]]),
        15 => polygon(&[[0.0, -12.0], [12.0, 0.0], [0.0, 12.0], [-12.0, 0.0]]),
        // Pointing up, its middle at the aim.
        16 => polygon(&[[0.0, -10.0], [10.0, 7.0], [-10.0, 7.0]]),
        17 => (0..8)
            .map(|i| {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                Part::Dot([13.0 * u * a.cos(), 13.0 * u * a.sin()], (1.7 * u).max(1.2))
            })
            .collect(),
        _ => {
            let mut c = chevron();
            c.push(small());
            c
        }
    }
}

/// The reticle chosen, white with a faint dark shadow (as the title's own), sized to the
/// output's height (RGBA in display values).
fn paint_crosshair(_width: u32, height: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    let parts = parts(RETICLE.load(Ordering::Acquire), height);
    let rim = (1.5 * height as f32 / 1440.0).max(1.0);
    let reach = (32.0 * height as f32 / 1440.0).max(12.0);
    let side = (2.0 * (reach + rim)).ceil() as u32 + 2;
    let c = side as f32 / 2.0;
    let mut px = Vec::with_capacity((side * side) as usize);
    for y in 0..side {
        for x in 0..side {
            let p = [x as f32 + 0.5 - c, y as f32 + 0.5 - c];
            let d = parts.iter().map(|part| part.distance(p)).fold(f32::INFINITY, f32::min);
            // Soft edges: a half-pixel ramp at the shape's edge and the shadow's.
            let shape = (0.5 - d).clamp(0.0, 1.0);
            let shadow = (rim + 0.5 - d).clamp(0.0, 1.0);
            let v = (255.0 * shape) as u8;
            px.push([v, v, v, (255.0 * (shape * 0.95).max(shadow * 0.45)) as u8]);
        }
    }
    Some((side, side, px))
}

pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

/// At the entry of the title's camera selector: the view mode at `mode`
/// is made first person while the option is on, and the title's own again
/// once it is off.
///
/// # Safety
/// `mode` is the title's view mode, readable and writable, on the thread
/// that selects the camera.
pub unsafe fn selecting(mode: *mut u32) {
    // SAFETY: the caller's view mode.
    let now = unsafe { mode.read_unaligned() };
    if on() {
        if now != FIRST_PERSON {
            if !HELD.swap(true, Ordering::Relaxed) {
                SAVED.store(now, Ordering::Relaxed);
            }
            // SAFETY: as above.
            unsafe { mode.write_unaligned(FIRST_PERSON) };
        }
    } else if HELD.swap(false, Ordering::Relaxed) {
        // SAFETY: as above.
        unsafe { mode.write_unaligned(SAVED.load(Ordering::Relaxed)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_first_person_and_gives_the_titles_mode_back() {
        let mut mode = 1u32;
        // SAFETY: a u32 of the test's own.
        let mut select = || unsafe {
            selecting(&mut mode);
            mode
        };
        assert_eq!(select(), 1);
        set(true);
        assert_eq!(select(), FIRST_PERSON);
        // Held: a second look does not take 2 for the title's mode.
        assert_eq!(select(), FIRST_PERSON);
        set(false);
        assert_eq!(select(), 1);
        assert_eq!(select(), 1);
    }
    /// Which pixels of a 1440p reticle a shape covers.
    fn mask(shape: u32) -> Vec<bool> {
        let parts = parts(shape, 1440);
        (-34..=34)
            .flat_map(|y| (-34..=34).map(move |x| [x as f32, y as f32]))
            .map(|p| parts.iter().any(|q| q.distance(p) < 0.0))
            .collect()
    }

    #[test]
    fn every_reticle_draws_fits_and_differs_and_has_a_choice() {
        let masks: Vec<_> = (0..RETICLES).map(mask).collect();
        for (i, m) in masks.iter().enumerate() {
            assert!(m.iter().any(|&b| b), "shape {i} draws nothing");
            // Nothing past the painted square's reach (32 px at 1440p): its edge rows stay clear.
            let edge = |x: i32, y: i32| m[((y + 34) * 69 + x + 34) as usize];
            assert!((-34..=34).all(|t| !edge(t, -34) && !edge(t, 34) && !edge(-34, t) && !edge(34, t)), "shape {i} is too big");
            for (j, n) in masks.iter().enumerate().skip(i + 1) {
                assert_ne!(m, n, "shapes {i} and {j} look the same");
            }
        }
        let row = larp_game::settings::SETTINGS.iter().find(|s| s.key == "first_person_reticle").expect("reticle row");
        assert_eq!(row.choices.len() as u32, RETICLES);
        assert!(row.choices.iter().enumerate().all(|(i, c)| c.value as usize == i));
    }
}
