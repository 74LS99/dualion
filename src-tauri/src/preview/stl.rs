//! STL previews: a small orthographic software renderer for 3D-printing
//! models. Reads binary and ASCII STL, fits the model to the requested
//! square and shades it with a simple two-light setup. No GPU or OS helper
//! is needed, so it also works on Linux.

use image::{DynamicImage, RgbaImage};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

/// Background PNG size cap. The viewer can ask for 4K, but a 2K render is
/// already crisp and keeps the depth buffer reasonably small.
const MAX_PX: u32 = 2048;

enum Source {
    Binary { count: u64 },
    Ascii,
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    if l > 1e-12 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn inspect(path: &Path) -> Option<Source> {
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 15 {
        return None;
    }
    let mut head = Vec::with_capacity(512);
    (&mut f).take(512).read_to_end(&mut head).ok()?;
    if head.len() >= 84 {
        let count = u32::from_le_bytes([head[80], head[81], head[82], head[83]]) as u64;
        if count > 0 {
            if let Some(expected) = count.checked_mul(50).and_then(|n| n.checked_add(84)) {
                if expected <= len {
                    return Some(Source::Binary { count });
                }
            }
        }
    }
    let text = String::from_utf8_lossy(&head);
    let start = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if start.len() >= 5 && start[..5].eq_ignore_ascii_case("solid") {
        return Some(Source::Ascii);
    }
    None
}

/// Calls `f` for every valid triangle (nine floats: three vertices, xyz).
fn read_tris(path: &Path, source: &Source, f: &mut dyn FnMut(&[f32; 9])) -> Option<()> {
    match *source {
        Source::Binary { count } => {
            let mut r = BufReader::with_capacity(64 * 1024, File::open(path).ok()?);
            r.seek(SeekFrom::Start(84)).ok()?;
            let mut rec = [0u8; 50];
            let mut tri = [0f32; 9];
            for _ in 0..count {
                r.read_exact(&mut rec).ok()?;
                let mut ok = true;
                for (i, slot) in tri.iter_mut().enumerate() {
                    let at = 12 + i * 4;
                    let v = f32::from_le_bytes([rec[at], rec[at + 1], rec[at + 2], rec[at + 3]]);
                    *slot = v;
                    ok &= v.is_finite();
                }
                if ok {
                    f(&tri);
                }
            }
            Some(())
        }
        Source::Ascii => {
            let mut r = BufReader::with_capacity(64 * 1024, File::open(path).ok()?);
            let mut line = Vec::with_capacity(256);
            let mut tri = [0f32; 9];
            let mut n = 0usize;
            let mut started = false;
            loop {
                line.clear();
                if r.read_until(b'\n', &mut line).ok()? == 0 {
                    break;
                }
                let text = String::from_utf8_lossy(&line);
                let mut parts = text.split_whitespace();
                let Some(first) = parts.next() else { continue };
                if !started && first.eq_ignore_ascii_case("solid") {
                    started = true;
                    continue;
                }
                if !first.eq_ignore_ascii_case("vertex") {
                    continue;
                }
                let (Some(x), Some(y), Some(z)) = (
                    parts.next().and_then(|s| s.parse::<f32>().ok()),
                    parts.next().and_then(|s| s.parse::<f32>().ok()),
                    parts.next().and_then(|s| s.parse::<f32>().ok()),
                ) else {
                    return None;
                };
                if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                    return None;
                }
                tri[n * 3] = x;
                tri[n * 3 + 1] = y;
                tri[n * 3 + 2] = z;
                n += 1;
                if n == 3 {
                    f(&tri);
                    n = 0;
                }
            }
            Some(())
        }
    }
}

/// Renders an STL file as a square RGBA image with a transparent background.
pub fn image(path: &Path, max_px: u32) -> Option<DynamicImage> {
    let source = inspect(path)?;

    // Fixed three-quarter front view. STL files are usually Z-up.
    let cam = normalize([0.55, -0.82, 0.46]);
    let right = normalize(cross([0.0, 0.0, 1.0], cam));
    let up = cross(cam, right);

    let mut xmin = f32::INFINITY;
    let mut xmax = f32::NEG_INFINITY;
    let mut ymin = f32::INFINITY;
    let mut ymax = f32::NEG_INFINITY;
    let mut zmin = f32::INFINITY;
    let mut zmax = f32::NEG_INFINITY;
    read_tris(path, &source, &mut |t| {
        for i in 0..3 {
            let p = [t[i * 3], t[i * 3 + 1], t[i * 3 + 2]];
            let x = dot(p, right);
            let y = dot(p, up);
            xmin = xmin.min(x);
            xmax = xmax.max(x);
            ymin = ymin.min(y);
            ymax = ymax.max(y);
            zmin = zmin.min(p[2]);
            zmax = zmax.max(p[2]);
        }
    })?;
    if !xmin.is_finite() || !xmax.is_finite() || !ymin.is_finite() || !ymax.is_finite() {
        return None;
    }
    let width = xmax - xmin;
    let height = ymax - ymin;
    let span = width.max(height);
    if span < 1e-9 {
        return None;
    }
    let zspan = (zmax - zmin).max(1e-9);

    let out = max_px.clamp(16, MAX_PX);
    let ss = if out <= 512 { 2 } else { 1 };
    let size = (out * ss) as usize;
    let size_f = size as f32;
    const MARGIN: f32 = 0.86;
    let scale = size_f * MARGIN / span;
    let cx = (xmin + xmax) * 0.5;
    let cy = (ymin + ymax) * 0.5;
    let half = size_f * 0.5;

    let light = normalize([
        right[0] * -0.55 + up[0] * 0.65 + cam[0] * 0.55,
        right[1] * -0.55 + up[1] * 0.65 + cam[1] * 0.55,
        right[2] * -0.55 + up[2] * 0.65 + cam[2] * 0.55,
    ]);
    let fill = normalize([
        right[0] * 0.60 + up[0] * -0.25 + cam[0] * 0.65,
        right[1] * 0.60 + up[1] * -0.25 + cam[1] * 0.65,
        right[2] * 0.60 + up[2] * -0.25 + cam[2] * 0.65,
    ]);
    let half_vec = normalize([light[0] + cam[0], light[1] + cam[1], light[2] + cam[2]]);

    let mut pixels = vec![0u8; size * size * 4];
    let mut depth = vec![f32::NEG_INFINITY; size * size];

    read_tris(path, &source, &mut |t| {
        let p = [
            [t[0], t[1], t[2]],
            [t[3], t[4], t[5]],
            [t[6], t[7], t[8]],
        ];
        let mut sx = [0f32; 3];
        let mut sy = [0f32; 3];
        let mut sz = [0f32; 3];
        let mut base = [[0f32; 3]; 3];
        for i in 0..3 {
            let v = p[i];
            sx[i] = half + (dot(v, right) - cx) * scale;
            sy[i] = half - (dot(v, up) - cy) * scale;
            sz[i] = dot(v, cam);
            let grad = ((v[2] - zmin) / zspan).clamp(0.0, 1.0);
            base[i] = [
                0.18 + 0.12 * grad,
                0.42 + 0.28 * grad,
                0.72 + 0.17 * grad,
            ];
        }

        let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let n = cross(u, v);
        let nl = dot(n, n).sqrt();
        if nl < 1e-12 {
            return;
        }
        let mut nf = [n[0] / nl, n[1] / nl, n[2] / nl];
        // STL normals are unreliable and windings vary: shade both sides.
        if dot(nf, cam) < 0.0 {
            nf = [-nf[0], -nf[1], -nf[2]];
        }
        let diffuse = dot(nf, light).max(0.0);
        let fill_d = dot(nf, fill).max(0.0);
        let rim = (1.0 - dot(nf, cam).abs()).powi(3) * 0.16;
        let spec = dot(nf, half_vec).max(0.0).powi(32) * 0.32;
        let shade = 0.30 + 0.17 * (0.5 + 0.5 * nf[2]) + 0.62 * diffuse + 0.16 * fill_d + rim;

        let denom = (sy[1] - sy[2]) * (sx[0] - sx[2]) + (sx[2] - sx[1]) * (sy[0] - sy[2]);
        if denom.abs() < 1e-7 {
            return;
        }
        let inv = 1.0 / denom;
        let lo_x = sx[0].min(sx[1]).min(sx[2]).floor().max(0.0) as i32;
        let hi_x = sx[0].max(sx[1]).max(sx[2]).ceil().min((size - 1) as f32) as i32;
        let lo_y = sy[0].min(sy[1]).min(sy[2]).floor().max(0.0) as i32;
        let hi_y = sy[0].max(sy[1]).max(sy[2]).ceil().min((size - 1) as f32) as i32;
        if lo_x > hi_x || lo_y > hi_y {
            return;
        }

        for yi in lo_y..=hi_y {
            let py = yi as f32 + 0.5;
            let row = yi as usize * size;
            for xi in lo_x..=hi_x {
                let px = xi as f32 + 0.5;
                let w0 = ((sy[1] - sy[2]) * (px - sx[2]) + (sx[2] - sx[1]) * (py - sy[2])) * inv;
                let w1 = ((sy[2] - sy[0]) * (px - sx[2]) + (sx[0] - sx[2]) * (py - sy[2])) * inv;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                let z = w0 * sz[0] + w1 * sz[1] + w2 * sz[2];
                let idx = row + xi as usize;
                if z <= depth[idx] {
                    continue;
                }
                depth[idx] = z;
                let mut rgb = [0f32; 3];
                for c in 0..3 {
                    let b = base[0][c] * w0 + base[1][c] * w1 + base[2][c] * w2;
                    rgb[c] = (b * shade + spec).clamp(0.0, 1.0);
                }
                let at = idx * 4;
                pixels[at] = (rgb[0] * 255.0 + 0.5) as u8;
                pixels[at + 1] = (rgb[1] * 255.0 + 0.5) as u8;
                pixels[at + 2] = (rgb[2] * 255.0 + 0.5) as u8;
                pixels[at + 3] = 255;
            }
        }
    })?;

    let rgba = if ss == 2 {
        downsample(&pixels, size, out as usize)
    } else {
        pixels
    };
    let img = RgbaImage::from_raw(out, out, rgba)?;
    Some(DynamicImage::ImageRgba8(img))
}

/// 2×2 box reduction in premultiplied alpha so edges stay clean.
fn downsample(src: &[u8], size: usize, out: usize) -> Vec<u8> {
    let mut dst = vec![0u8; out * out * 4];
    for y in 0..out {
        for x in 0..out {
            let mut sum = [0u32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let at = ((y * 2 + dy) * size + (x * 2 + dx)) * 4;
                    let a = src[at + 3] as u32;
                    sum[0] += src[at] as u32 * a;
                    sum[1] += src[at + 1] as u32 * a;
                    sum[2] += src[at + 2] as u32 * a;
                    sum[3] += a;
                }
            }
            let at = (y * out + x) * 4;
            if let (Some(r), Some(g), Some(b)) = (
                sum[0].checked_div(sum[3]),
                sum[1].checked_div(sum[3]),
                sum[2].checked_div(sum[3]),
            ) {
                dst[at] = r as u8;
                dst[at + 1] = g as u8;
                dst[at + 2] = b as u8;
            }
            dst[at + 3] = (sum[3] / 4) as u8;
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dualion-stl-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    fn cube() -> Vec<[f32; 3]> {
        let v = [
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [1., 0., 1.],
            [1., 1., 1.],
            [0., 1., 1.],
        ];
        let faces = [
            [0, 2, 1], [0, 3, 2],
            [4, 5, 6], [4, 6, 7],
            [0, 1, 5], [0, 5, 4],
            [2, 3, 7], [2, 7, 6],
            [1, 2, 6], [1, 6, 5],
            [3, 0, 4], [3, 4, 7],
        ];
        let mut tris = Vec::new();
        for f in faces {
            for i in f {
                tris.push(v[i]);
            }
        }
        tris
    }

    fn write_binary(path: &Path, tris: &[[f32; 3]]) {
        let mut out = Vec::new();
        out.extend_from_slice(&[0u8; 80]);
        out.extend_from_slice(&((tris.len() / 3) as u32).to_le_bytes());
        for t in tris.chunks(3) {
            out.extend_from_slice(&[0u8; 12]);
            for v in t {
                for c in v {
                    out.extend_from_slice(&c.to_le_bytes());
                }
            }
            out.extend_from_slice(&[0u8; 2]);
        }
        File::create(path).unwrap().write_all(&out).unwrap();
    }

    fn write_ascii(path: &Path, tris: &[[f32; 3]]) {
        let mut out = String::from("solid test\n");
        for t in tris.chunks(3) {
            out.push_str("facet normal 0 0 0\nouter loop\n");
            for v in t {
                out.push_str(&format!("vertex {} {} {}\n", v[0], v[1], v[2]));
            }
            out.push_str("endloop\nendfacet\n");
        }
        out.push_str("endsolid test\n");
        File::create(path).unwrap().write_all(out.as_bytes()).unwrap();
    }

    #[test]
    fn renders_binary_and_ascii_stl() {
        let tris = cube();
        let bin = tmp("cube.stl");
        let asc = tmp("cube-ascii.stl");
        write_binary(&bin, &tris);
        write_ascii(&asc, &tris);
        for p in [bin, asc] {
            let img = image(&p, 96).unwrap();
            assert_eq!((img.width(), img.height()), (96, 96));
            let rgba = img.to_rgba8();
            let filled = rgba.pixels().filter(|p| p[3] > 0).count();
            assert!(filled > 1500, "model should cover a good part of the thumbnail");
            assert!(rgba.get_pixel(48, 48)[3] > 0);
            let _ = std::fs::remove_file(&p);
        }
    }

    #[test]
    fn rejects_non_stl() {
        let p = tmp("bad.stl");
        std::fs::write(&p, b"not a model").unwrap();
        assert!(image(&p, 64).is_none());
        let _ = std::fs::remove_file(&p);
    }
}
