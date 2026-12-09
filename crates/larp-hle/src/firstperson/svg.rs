//! Reticles of the player's own, as SVG files in `crosshairs\` beside the
//! package's `bin\` (or `LARP_CROSSHAIRS_DIR`), read into [`Part`]s at the start.
//!
//! A subset of SVG, enough for a crosshair: `<line>`, `<polyline>`,
//! `<polygon>`, `<rect>`, `<circle>`, `<ellipse>` and `<path>` (M L H V C S Q T
//! A Z, either case; curves are cut into short lines, an arc is a straight
//! line to its end), with `fill`, `stroke` and `stroke-width` as attributes or
//! in `style`, inherited from `<g>`. Colours are not used: a reticle is white
//! with a dark rim, as the built-in ones. Not read: `transform`, gradients,
//! text, masks, filters, `<use>`.
//!
//! The drawing's `viewBox` (else its `width` and `height`, else 0 0 64 64) is
//! fitted, centred, into 60 pixels of a 1440-high output; the middle of the
//! viewBox is the aim.
//!
//! The folder is where every reticle comes from: when it holds no SVG, the
//! built-in shapes are written into it ([`seed`], [`builtin_svg`]) and read
//! back, so they can be edited, removed or added to. The shapes in the code
//! are used only when the folder cannot be read or written.

use super::Part;
use std::path::{Path, PathBuf};

/// The size the viewBox's longer side is fitted into, in pixels at 1440p
/// (the painted square reaches 32 from the middle).
const FIT: f32 = 60.0;
/// Files read at most.
pub(crate) const MOST: usize = 64;
/// Parts a reticle keeps at most (each pixel looks at every one).
const MOST_PARTS: usize = 2000;
/// Lines a curve is cut into.
const CURVE_STEPS: usize = 12;

/// A reticle read from a file.
pub(crate) struct Reticle {
    /// The file's name without `.svg`: its name in the menu and the settings file.
    pub(crate) name: String,
    /// In pixels at 1440p from the aim (y down).
    pub(crate) parts: Vec<Part>,
}

/// The folder: `LARP_CROSSHAIRS_DIR`, else `crosshairs` in the package's folder.
pub(crate) fn folder() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("LARP_CROSSHAIRS_DIR")
        && !p.trim().is_empty()
    {
        return Some(PathBuf::from(p.trim()));
    }
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.parent()?.join("crosshairs"))
}

/// Reads every `*.svg` in `dir` (not below it), by name, at most [`MOST`].
/// The built-ins' names (`builtin`) come first in their order, the rest by name.
pub(crate) fn load(dir: &Path, builtin: &[&str]) -> Vec<Reticle> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("svg")))
        .collect();
    let stem = |p: &PathBuf| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    files.sort_by_key(|p| {
        let n = stem(p);
        (builtin.iter().position(|b| b.eq_ignore_ascii_case(&n)).unwrap_or(usize::MAX), n)
    });
    let mut out = Vec::new();
    for path in files {
        if out.len() == MOST {
            tracing::warn!("reticles: more than {MOST} files in {}, the rest are not read", dir.display());
            break;
        }
        let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| parse(&t)) {
            Ok(parts) => {
                tracing::info!("reticles: {} read, {} parts", path.display(), parts.len());
                out.push(Reticle { name, parts });
            }
            Err(e) => tracing::warn!("reticles: {} not used: {e}", path.display()),
        }
    }
    out
}

/// Writes the built-in shapes into `dir` as `<name>.svg` when it holds no SVG
/// file yet (the first start; also after the player empties it).
pub(crate) fn seed(dir: &Path, names: &[&str]) {
    let any = std::fs::read_dir(dir).is_ok_and(|e| {
        e.filter_map(Result::ok).any(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("svg")))
    });
    if any {
        return;
    }
    if let Err(e) = std::fs::create_dir_all(dir) {
        tracing::warn!("crosshairs: {} not made ({e}), the built-in shapes are used", dir.display());
        return;
    }
    for (i, name) in names.iter().enumerate() {
        let file = dir.join(format!("{name}.svg"));
        if let Err(e) = std::fs::write(&file, builtin_svg(i as u32)) {
            tracing::warn!("crosshairs: {} not written: {e}", file.display());
        }
    }
    tracing::info!("crosshairs: the {} built-in shapes written to {}", names.len(), dir.display());
}

/// A built-in shape as SVG (viewBox 64 wide around the aim, as it is drawn at 1440p).
pub(crate) fn builtin_svg(shape: u32) -> String {
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-32 -32 64 64\" width=\"64\" height=\"64\">\n\
         <!-- A larp reticle: edit it, or copy it under a new name, then restart the game. The middle (0,0) is the aim. -->\n\
         <rect x=\"-32\" y=\"-32\" width=\"64\" height=\"64\" fill=\"none\"/>\n",
    );
    let f = |v: f32| format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').to_owned();
    for p in super::builtin_parts(shape, 1440) {
        let line = match p {
            Part::Disc(r) => format!("<circle cx=\"0\" cy=\"0\" r=\"{}\" fill=\"white\"/>", f(r)),
            Part::Dot(c, r) => format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"white\"/>", f(c[0]), f(c[1]), f(r)),
            Part::Ring(r, w) => format!("<circle cx=\"0\" cy=\"0\" r=\"{}\" fill=\"none\" stroke=\"white\" stroke-width=\"{}\"/>", f(r), f(w)),
            Part::RingAt(c, r, w) => format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"white\" stroke-width=\"{}\"/>",
                f(c[0]),
                f(c[1]),
                f(r),
                f(w)
            ),
            Part::Line(a, b, w) => format!(
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"white\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
                f(a[0]),
                f(a[1]),
                f(b[0]),
                f(b[1]),
                f(w)
            ),
            Part::Fill(pts) => format!(
                "<polygon points=\"{}\" fill=\"white\"/>",
                pts.iter().map(|q| format!("{},{}", f(q[0]), f(q[1]))).collect::<Vec<_>>().join(" ")
            ),
        };
        s.push_str(&line);
        s.push('\n');
    }
    s.push_str("</svg>\n");
    s
}

/// What is drawn, inherited down the groups.
#[derive(Clone, Copy)]
struct Paint {
    fill: bool,
    stroke: bool,
    width: f32,
}

/// The parts of an SVG document, fitted (see the module).
pub(crate) fn parse(text: &str) -> Result<Vec<Part>, String> {
    let mut stack = vec![Paint { fill: true, stroke: false, width: 1.0 }];
    let mut view: Option<[f32; 4]> = None;
    // Shapes in the drawing's own units, fitted at the end.
    let mut raw: Vec<Part> = Vec::new();
    let mut rest = text;
    let mut seen_svg = false;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        if let Some(r) = rest.strip_prefix("!--") {
            rest = r.find("-->").map_or("", |e| &r[e + 3..]);
            continue;
        }
        let end = rest.find('>').ok_or("a tag is not closed")?;
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            let name = name.trim();
            if (name == "g" || name == "svg" || name == "a") && stack.len() > 1 {
                stack.pop();
            }
            continue;
        }
        let closed = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let name_end = tag.find(|c: char| c.is_whitespace()).unwrap_or(tag.len());
        let name = &tag[..name_end];
        let attrs = attributes(&tag[name_end..]);
        let get = |k: &str| attrs.iter().find(|(a, _)| *a == k).map(|(_, v)| v.as_str());
        let num = |k: &str| get(k).and_then(number).unwrap_or(0.0);
        let here = paint(*stack.last().expect("the root"), &attrs);
        if get("display") == Some("none") || get("visibility") == Some("hidden") {
            if !closed && matches!(name, "g" | "svg" | "a") {
                stack.push(Paint { fill: false, stroke: false, width: 0.0 });
            }
            continue;
        }
        let mut add = |subpaths: Vec<(Vec<[f32; 2]>, bool)>| {
            for (pts, closed_path) in subpaths {
                if here.fill && pts.len() >= 3 {
                    raw.push(Part::Fill(pts.clone()));
                }
                if here.stroke && here.width > 0.0 {
                    for w in pts.windows(2) {
                        raw.push(Part::Line(w[0], w[1], here.width));
                    }
                    if closed_path && pts.len() > 2 {
                        raw.push(Part::Line(pts[pts.len() - 1], pts[0], here.width));
                    }
                }
            }
        };
        match name {
            "svg" if !seen_svg => {
                seen_svg = true;
                view = get("viewBox").map(numbers).filter(|v| v.len() == 4 && v[2] > 0.0 && v[3] > 0.0).map(|v| [v[0], v[1], v[2], v[3]]);
                if view.is_none() {
                    let (w, h) = (num("width"), num("height"));
                    if w > 0.0 && h > 0.0 {
                        view = Some([0.0, 0.0, w, h]);
                    }
                }
                if !closed {
                    stack.push(here);
                }
            }
            "g" | "svg" | "a" => {
                if !closed {
                    stack.push(here);
                }
            }
            "line" => add(vec![(vec![[num("x1"), num("y1")], [num("x2"), num("y2")]], false)]),
            "polyline" | "polygon" => {
                let v = numbers(get("points").unwrap_or(""));
                let pts: Vec<[f32; 2]> = v.chunks_exact(2).map(|c| [c[0], c[1]]).collect();
                add(vec![(pts, name == "polygon")]);
            }
            "rect" => {
                let (x, y, w, h) = (num("x"), num("y"), num("width"), num("height"));
                if w > 0.0 && h > 0.0 {
                    add(vec![(vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]], true)]);
                }
            }
            "circle" => {
                let (c, r) = ([num("cx"), num("cy")], num("r"));
                if r > 0.0 {
                    if here.fill {
                        raw.push(Part::Dot(c, r));
                    }
                    if here.stroke && here.width > 0.0 {
                        raw.push(Part::RingAt(c, r, here.width));
                    }
                }
            }
            "ellipse" => {
                let (cx, cy, rx, ry) = (num("cx"), num("cy"), num("rx"), num("ry"));
                if rx > 0.0 && ry > 0.0 {
                    let pts = (0..32)
                        .map(|i| {
                            let a = i as f32 * std::f32::consts::TAU / 32.0;
                            [cx + rx * a.cos(), cy + ry * a.sin()]
                        })
                        .collect();
                    add(vec![(pts, true)]);
                }
            }
            "path" => add(path(get("d").unwrap_or(""))),
            _ => {}
        }
        if raw.len() > MOST_PARTS {
            return Err(format!("more than {MOST_PARTS} pieces; simplify the drawing"));
        }
    }
    if !seen_svg {
        return Err("no <svg> element".into());
    }
    if raw.is_empty() {
        return Err("nothing drawn (only line, polyline, polygon, rect, circle, ellipse and path are read)".into());
    }
    let [x, y, w, h] = view.unwrap_or([0.0, 0.0, 64.0, 64.0]);
    let k = FIT / w.max(h);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let at = |p: [f32; 2]| [(p[0] - cx) * k, (p[1] - cy) * k];
    Ok(raw
        .into_iter()
        .map(|p| match p {
            Part::Line(a, b, wd) => Part::Line(at(a), at(b), wd * k),
            Part::Dot(c, r) => Part::Dot(at(c), r * k),
            Part::RingAt(c, r, wd) => Part::RingAt(at(c), r * k, wd * k),
            Part::Fill(pts) => Part::Fill(pts.into_iter().map(at).collect()),
            other => other,
        })
        .collect())
}

/// `key="value"` pairs (either quote).
fn attributes(s: &str) -> Vec<(&str, String)> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(eq) = rest.find('=') {
        let key = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else { break };
        let Some(close) = after[1..].find(q) else { break };
        out.push((key.rsplit(char::is_whitespace).next().unwrap_or(key), after[1..1 + close].to_owned()));
        rest = &after[close + 2..];
    }
    out
}

/// The paint of an element: its parent's, changed by its attributes and `style`.
fn paint(mut p: Paint, attrs: &[(&str, String)]) -> Paint {
    let mut set = |k: &str, v: &str| {
        let v = v.trim();
        match k.trim() {
            "fill" => p.fill = v != "none" && v != "transparent",
            "stroke" => p.stroke = v != "none" && v != "transparent",
            "stroke-width" => p.width = number(v).unwrap_or(p.width),
            _ => {}
        }
    };
    for (k, v) in attrs {
        set(k, v);
    }
    if let Some((_, style)) = attrs.iter().find(|(k, _)| *k == "style") {
        for decl in style.split(';') {
            if let Some((k, v)) = decl.split_once(':') {
                set(k, v);
            }
        }
    }
    p
}

/// A length (`px` and other units dropped).
fn number(s: &str) -> Option<f32> {
    numbers(s).first().copied()
}

/// The numbers of a list as SVG writes them (`1,2 3-4.5.5e1`).
fn numbers(s: &str) -> Vec<f32> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        if b[i] == b'-' || b[i] == b'+' {
            i += 1;
        }
        let (mut digits, mut dot) = (false, false);
        while i < b.len() {
            match b[i] {
                b'0'..=b'9' => digits = true,
                b'.' if !dot => dot = true,
                _ => break,
            }
            i += 1;
        }
        if digits && i < b.len() && (b[i] == b'e' || b[i] == b'E') {
            let mut j = i + 1;
            if j < b.len() && (b[j] == b'-' || b[j] == b'+') {
                j += 1;
            }
            if j < b.len() && b[j].is_ascii_digit() {
                i = j;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
        }
        if digits {
            if let Ok(v) = s[start..i].parse::<f32>() {
                out.push(v);
            }
        } else {
            i = start + 1;
        }
    }
    out
}

/// A path's `d`: its subpaths as points, and whether each is closed.
fn path(d: &str) -> Vec<(Vec<[f32; 2]>, bool)> {
    // Commands with their numbers.
    let mut cmds: Vec<(char, Vec<f32>)> = Vec::new();
    let mut from = 0;
    for (i, c) in d.char_indices() {
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            if let Some(last) = cmds.last_mut() {
                last.1 = numbers(&d[from..i]);
            }
            cmds.push((c, Vec::new()));
            from = i + 1;
        }
    }
    if let Some(last) = cmds.last_mut() {
        last.1 = numbers(&d[from..]);
    }
    let mut out = Vec::new();
    let mut cur: Vec<[f32; 2]> = Vec::new();
    let (mut p, mut start) = ([0.0f32; 2], [0.0f32; 2]);
    // The last control point, for S and T.
    let mut ctrl: Option<[f32; 2]> = None;
    let flush = |cur: &mut Vec<[f32; 2]>, out: &mut Vec<(Vec<[f32; 2]>, bool)>, closed| {
        if cur.len() >= 2 {
            out.push((std::mem::take(cur), closed));
        }
        cur.clear();
    };
    for (c, n) in cmds {
        let rel = c.is_ascii_lowercase();
        let o = |p: [f32; 2], x: f32, y: f32| if rel { [p[0] + x, p[1] + y] } else { [x, y] };
        let mut next_ctrl = None;
        match c.to_ascii_uppercase() {
            'M' => {
                flush(&mut cur, &mut out, false);
                for (k, xy) in n.chunks_exact(2).enumerate() {
                    p = o(p, xy[0], xy[1]);
                    if k == 0 {
                        start = p;
                    }
                    cur.push(p);
                }
            }
            'L' => {
                for xy in n.chunks_exact(2) {
                    p = o(p, xy[0], xy[1]);
                    cur.push(p);
                }
            }
            'H' => {
                for x in &n {
                    p = [if rel { p[0] + x } else { *x }, p[1]];
                    cur.push(p);
                }
            }
            'V' => {
                for y in &n {
                    p = [p[0], if rel { p[1] + y } else { *y }];
                    cur.push(p);
                }
            }
            'C' | 'S' | 'Q' | 'T' => {
                let up = c.to_ascii_uppercase();
                let take = match up {
                    'C' => 6,
                    'S' | 'Q' => 4,
                    _ => 2,
                };
                let mut last = ctrl;
                for v in n.chunks_exact(take) {
                    if cur.is_empty() {
                        cur.push(p);
                    }
                    let mirror = last.map_or(p, |q| [2.0 * p[0] - q[0], 2.0 * p[1] - q[1]]);
                    let (c1, c2, end) = match up {
                        'C' => (o(p, v[0], v[1]), o(p, v[2], v[3]), o(p, v[4], v[5])),
                        'S' => (mirror, o(p, v[0], v[1]), o(p, v[2], v[3])),
                        'Q' => {
                            let q = o(p, v[0], v[1]);
                            let e = o(p, v[2], v[3]);
                            (lerp(p, q, 2.0 / 3.0), lerp(e, q, 2.0 / 3.0), e)
                        }
                        _ => {
                            let e = o(p, v[0], v[1]);
                            (lerp(p, mirror, 2.0 / 3.0), lerp(e, mirror, 2.0 / 3.0), e)
                        }
                    };
                    for s in 1..=CURVE_STEPS {
                        cur.push(cubic(p, c1, c2, end, s as f32 / CURVE_STEPS as f32));
                    }
                    // For S and T the next mirror is the control just used.
                    last = Some(if matches!(up, 'Q' | 'T') { if up == 'Q' { o(p, v[0], v[1]) } else { mirror } } else { c2 });
                    p = end;
                }
                next_ctrl = last;
            }
            'A' => {
                for v in n.chunks_exact(7) {
                    if cur.is_empty() {
                        cur.push(p);
                    }
                    p = o(p, v[5], v[6]);
                    cur.push(p);
                }
            }
            'Z' => {
                flush(&mut cur, &mut out, true);
                p = start;
            }
            _ => {}
        }
        ctrl = next_ctrl;
    }
    flush(&mut cur, &mut out, false);
    out
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn cubic(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], t: f32) -> [f32; 2] {
    let (ab, bc, cd) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
    lerp(lerp(ab, bc, t), lerp(bc, cd, t), t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covers(parts: &[Part], p: [f32; 2]) -> bool {
        parts.iter().any(|q| q.distance(p) < 0.0)
    }

    #[test]
    fn numbers_as_svg_writes_them() {
        assert_eq!(numbers("1,2 3-4.5.5e1 6px"), vec![1.0, 2.0, 3.0, -4.5, 5.0, 6.0]);
    }

    #[test]
    fn shapes_are_fitted_around_the_middle() {
        // A 100-wide drawing: its middle (50,50) is the aim, 100 units are 60 px.
        let svg = r##"<svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="5"/>
            <line x1="50" y1="0" x2="50" y2="30" stroke="#fff" stroke-width="4"/></svg>"##;
        let parts = parse(svg).expect("read");
        assert!(covers(&parts, [0.0, 0.0]), "the dot at the aim");
        assert!(covers(&parts, [0.0, -25.0]), "the line above");
        assert!(!covers(&parts, [10.0, 10.0]));
        assert!(!covers(&parts, [0.0, 25.0]), "nothing below");
    }

    #[test]
    fn fill_none_and_groups_and_style() {
        let svg = r##"<?xml version="1.0"?><!-- c --><svg width="64" height="64">
            <g style="fill:none;stroke:white;stroke-width:2"><rect x="16" y="16" width="32" height="32"/></g>
            <rect x="0" y="0" width="4" height="4" display="none"/></svg>"##;
        let parts = parse(svg).expect("read");
        assert!(!covers(&parts, [0.0, 0.0]), "an outline, not filled");
        assert!(covers(&parts, [-15.0, 0.0]), "its left side");
        assert!(!covers(&parts, [-29.0, -29.0]), "the hidden one");
    }

    #[test]
    fn paths_with_curves_and_relative_moves() {
        let svg = r##"<svg viewBox="-32 -32 64 64"><path d="M-10 0 h20 M0-10v20 M-20 20 q20 -10 40 0 z" fill="none" stroke="#fff" stroke-width="2"/></svg>"##;
        let parts = parse(svg).expect("read");
        assert!(covers(&parts, [-9.0 * 60.0 / 64.0, 0.0]));
        assert!(covers(&parts, [0.0, 9.0 * 60.0 / 64.0]));
        assert!(covers(&parts, [0.0, 15.0 * 60.0 / 64.0]), "the curve's top");
    }

    #[test]
    fn bad_files_say_why() {
        assert!(parse("<html/>").is_err());
        assert!(parse("<svg viewBox=\"0 0 10 10\"><text>x</text></svg>").is_err());
        assert!(parse("<svg").is_err());
    }

    #[test]
    fn every_builtin_reads_back_as_itself() {
        for shape in 0..super::super::RETICLES {
            let back = parse(&builtin_svg(shape)).expect("read");
            let own = super::super::builtin_parts(shape, 1440);
            // The viewBox is 64 fitted into 60: compare at that scale.
            let k = FIT / 64.0;
            let mut differ = 0;
            for y in -30..=30 {
                for x in -30..=30 {
                    let p = [x as f32, y as f32];
                    let q = [p[0] / k, p[1] / k];
                    if covers(&back, p) != covers(&own, q) {
                        differ += 1;
                    }
                }
            }
            assert!(differ < 40, "shape {shape}: {differ} pixels differ");
        }
    }
    #[test]
    fn an_empty_folder_gets_the_builtins_and_they_come_first() {
        let dir = std::env::temp_dir().join(format!("larp-crosshairs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let names = ["dashes", "dot", "cross+dot"];
        seed(&dir, &names);
        std::fs::write(dir.join("aaa mine.svg"), "<svg viewBox=\"0 0 10 10\"><circle cx=\"5\" cy=\"5\" r=\"1\"/></svg>").unwrap();
        std::fs::write(dir.join("broken.svg"), "<html/>").unwrap();
        let got: Vec<String> = load(&dir, &names).into_iter().map(|r| r.name).collect();
        assert_eq!(got, ["dashes", "dot", "cross+dot", "aaa mine"]);
        // Not seeded again over the player's files.
        std::fs::remove_file(dir.join("dot.svg")).unwrap();
        seed(&dir, &names);
        assert!(!dir.join("dot.svg").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// Writes the built-ins to `LARP_CROSSHAIRS_DIR` now, without the game:
    /// `wine larp_hle-*.exe --ignored write_builtin_crosshairs`.
    #[test]
    #[ignore]
    fn write_builtin_crosshairs() {
        let dir = PathBuf::from(std::env::var("LARP_CROSSHAIRS_DIR").expect("LARP_CROSSHAIRS_DIR"));
        let names: Vec<&str> = super::super::builtin_setting().choices.iter().map(|c| c.text).collect();
        seed(&dir, &names);
        assert_eq!(load(&dir, &names).len(), names.len());
    }
}
