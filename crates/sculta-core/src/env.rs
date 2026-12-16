//! An equirectangular environment map, with the mip chain a rough surface needs.
//!
//! The renderer's analytic sky can light a set and give a polished plate a highlight with a
//! shape, but it cannot give a *rough* plate a picture of the room: a metal surface is a blurry
//! mirror, and what it is blurring has to be there. Until now roughness only widened an invented
//! softbox, which is a sketch of the idea.
//!
//! What is stored is a Radiance `.hdr` (RGBE), prefiltered into mips. Prefiltering is what makes
//! rough reflections cheap: rather than sampling many directions per pixel, a rough surface reads
//! a small mip. It is not a true prefiltered radiance map - that needs a microfacet lobe per
//! texel, per mip - but mip level as a function of roughness is within a stop of it for studio
//! environments, and it is honest about being an approximation.

/// One level of the chain: a width, a height and width*height linear RGB triples.
#[derive(Clone)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub px: Vec<[f32; 3]>,
}

pub struct EnvMap {
    pub levels: Vec<Level>,
}

impl EnvMap {
    /// Dearest level: full resolution.
    pub fn base(&self) -> &Level {
        &self.levels[0]
    }

    /// How many mips exist including the base.
    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    /// Read a Radiance `.hdr` file: RGBE pixels, either flat or new-style run-length encoded.
    ///
    /// RGBE is a shared exponent format: three 8-bit mantissas and one 8-bit exponent, so the
    /// value is `mantissa * 2^(e-136)`. It is the format HDRIs are actually distributed in, and
    /// it is the reason a "real environment" here does not need a heavy float container.
    pub fn from_hdr(bytes: &[u8]) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("empty environment file".to_string());
        }
        let mut pos = 0usize;
        let line = |pos: &mut usize| -> Option<String> {
            let start = *pos;
            while *pos < bytes.len() && bytes[*pos] != b'\n' {
                *pos += 1;
            }
            if *pos >= bytes.len() {
                return None;
            }
            let s = String::from_utf8_lossy(&bytes[start..*pos]).to_string();
            *pos += 1;
            Some(s)
        };
        let magic = line(&mut pos).ok_or("no header")?;
        if !magic.starts_with("#?") {
            return Err(format!("not a Radiance file (magic {magic:?})"));
        }
        let channels = 4usize;
        loop {
            let l = line(&mut pos).ok_or("header ended early")?;
            let l = l.trim().to_string();
            if l.is_empty() {
                break;
            }
            if let Some(rest) = l.strip_prefix("FORMAT=") {
                let f = rest.trim();
                if f != "32-bit_rle_rgbe" {
                    return Err(format!("unsupported Radiance format {f:?}"));
                }
            }
        }
        // The resolution line comes *after* the blank line that ends the header. Reading the
        // header until empty and the size afterwards is the whole Radiance layout; looking for
        // -Y inside the header finds nothing and reports "no size".
        let res_line = line(&mut pos).ok_or("no resolution line")?;
        let parts: Vec<String> = res_line.split_whitespace().map(|s| s.to_string()).collect();
        if parts.len() != 4 {
            return Err(format!("bad resolution line {res_line:?}"));
        }
        let dim = |s: &str| -> Result<usize, String> {
            s.parse::<usize>().map_err(|_| format!("bad dimension {s:?}"))
        };
        let height = dim(&parts[1])?;
        let width = dim(&parts[3])?;
        if width == 0 || height == 0 {
            return Err("environment has no size".to_string());
        }
        // Two checks were merged: the scanline header must claim this width, or the data is flat.
        let mut px = vec![[0.0f32; 3]; width * height];
        // New-style RLE: each scanline starts with 2,2,hi,lo and holds four channels separately.
        for y in 0..height {
            let mut run = [0u8; 4];
            if pos + 4 > bytes.len() {
                return Err("environment ended mid-scanline".to_string());
            }
            run.copy_from_slice(&bytes[pos..pos + 4]);
            let rle = run[0] == 2 && run[1] == 2 && ((run[2] as usize) << 8 | run[3] as usize) == width
                && width >= 8
                && width < 32768;
            if !rle {
                // Flat scanline of raw RGBE quadruples.
                let need = width * channels;
                if pos + need > bytes.len() {
                    return Err("environment ended mid-scanline".to_string());
                }
                for x in 0..width {
                    let o = pos + x * 4;
                    px[y * width + x] = rgbe_to_rgb(&bytes[o..o + 4]);
                }
                pos += need;
                continue;
            }
            pos += 4;
            let mut chans = vec![0u8; width * 4];
            for c in 0..4 {
                let mut x = 0usize;
                while x < width {
                    let count = *bytes.get(pos).ok_or("truncated RLE")? as usize;
                    pos += 1;
                    if count > 128 {
                        let n = count - 128;
                        let v = *bytes.get(pos).ok_or("truncated RLE run")?;
                        pos += 1;
                        for _ in 0..n {
                            if x >= width {
                                return Err("RLE run overruns the scanline".to_string());
                            }
                            chans[c * width + x] = v;
                            x += 1;
                        }
                    } else {
                        if count == 0 || x + count > width || pos + count > bytes.len() {
                            return Err("malformed RLE literal".to_string());
                        }
                        for _ in 0..count {
                            chans[c * width + x] = bytes[pos];
                            pos += 1;
                            x += 1;
                        }
                    }
                }
            }
            for x in 0..width {
                let q = [chans[x], chans[width + x], chans[2 * width + x], chans[3 * width + x]];
                px[y * width + x] = rgbe_to_rgb(&q);
            }
        }
        Ok(Self::with_mips(width, height, px))
    }

    /// An environment of one constant radiance in every direction.
    ///
    /// This is the white furnace: under a uniform sky a diffuse surface has to come out at its own
    /// albedo, from every angle, with no variation - any shading term that depends on direction
    /// shows up immediately as a gradient across a flat object. It is the cheapest honest test of
    /// an ambient path that exists, and it is also usable: a photographer's light tent is exactly
    /// this.
    pub fn uniform(radiance: [f32; 3]) -> Self {
        let (w, h) = (16, 8);
        Self::with_mips(w, h, vec![radiance; w * h])
    }

    /// Build the mip chain from a full-resolution image.
    pub fn with_mips(width: usize, height: usize, px: Vec<[f32; 3]>) -> Self {
        let mut levels = vec![Level { width, height, px }];
        // Downsample while both sides can still shrink: an equirect level below 8x4 has no
        // directional information left and the top mips just cost samples.
        loop {
            let last = levels.last().expect("base level");
            if last.width <= 8 || last.height <= 4 {
                break;
            }
            let w = (last.width / 2).max(1);
            let h = (last.height / 2).max(1);
            let mut next = vec![[0.0f32; 3]; w * h];
            for y in 0..h {
                for x in 0..w {
                    // 2x2 box. Four taps is a crude filter, but the chain's job is to hold
                    // *less* detail per level, and a box is unbiased for that.
                    let mut acc = [0.0f32; 3];
                    let mut n = 0.0f32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let sx = (x * 2 + dx).min(last.width - 1);
                            let sy = (y * 2 + dy).min(last.height - 1);
                            let s = last.px[sy * last.width + sx];
                            for i in 0..3 {
                                acc[i] += s[i];
                            }
                            n += 1.0;
                        }
                    }
                    for i in 0..3 {
                        acc[i] /= n;
                    }
                    next[y * w + x] = acc;
                }
            }
            levels.push(Level { width: w, height: h, px: next });
        }
        Self { levels }
    }

    /// Bilinear sample at a direction, choosing the mip level from roughness.
    ///
    /// `u` runs around the horizon, `v` from the zenith down. Wrapping is handled in u only:
    /// v wraps in a sphere but the poles are single directions, and clamping there avoids the
    /// classic equirect seam artefact at the top of the image.
    pub fn sample(&self, dir: [f64; 3], roughness: f32) -> [f32; 3] {
        let (u, v) = equirect_uv(dir);
        let n = self.levels.len() as f32;
        // Roughness to mip: a smooth lobe needs a smaller mip than a sharp one, and the square
        // root keeps the low end from jumping straight to "blurred".
        let lod = (roughness.clamp(0.0, 1.0).sqrt() * (n - 1.0)).clamp(0.0, n - 1.0);
        let lo = lod.floor() as usize;
        let hi = (lo + 1).min(self.levels.len() - 1);
        let t = lod - lo as f32;
        let a = sample_level(&self.levels[lo], u, v);
        if hi == lo || t <= 1e-4 {
            return a;
        }
        let b = sample_level(&self.levels[hi], u, v);
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    }
}

fn sample_level(level: &Level, u: f32, v: f32) -> [f32; 3] {
    let x = u * level.width as f32 - 0.5;
    let y = v.clamp(0.0, 1.0) * level.height as f32 - 0.5;
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;
    let wrap_x = |i: i64| -> usize {
        let n = level.width as i64;
        i.rem_euclid(n) as usize
    };
    let clamp_y = |i: i64| -> usize { i.clamp(0, level.height as i64 - 1) as usize };
    let p00 = level.px[clamp_y(y0 as i64) * level.width + wrap_x(x0 as i64)];
    let p10 = level.px[clamp_y(y0 as i64) * level.width + wrap_x(x0 as i64 + 1)];
    let p01 = level.px[clamp_y(y0 as i64 + 1) * level.width + wrap_x(x0 as i64)];
    let p11 = level.px[clamp_y(y0 as i64 + 1) * level.width + wrap_x(x0 as i64 + 1)];
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let top = p00[i] + (p10[i] - p00[i]) * fx;
        let bottom = p01[i] + (p11[i] - p01[i]) * fx;
        out[i] = top + (bottom - top) * fy;
    }
    out
}

/// Direction to equirectangular coordinates. +Z is up; u wraps around, v runs from zenith to nadir.
pub fn equirect_uv(dir: [f64; 3]) -> (f32, f32) {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if len < 1e-12 {
        return (0.0, 0.5);
    }
    let (x, y, z) = (dir[0] / len, dir[1] / len, dir[2] / len);
    let u = (0.5 + y.atan2(x) / (2.0 * std::f64::consts::PI)) as f32;
    let v = (0.5 - z.asin() / std::f64::consts::PI) as f32;
    (u.rem_euclid(1.0), v.clamp(0.0, 1.0))
}

fn rgbe_to_rgb(q: &[u8]) -> [f32; 3] {
    if q[3] == 0 {
        return [0.0; 3];
    }
    // mantissa * 2^(e - 136), the Radiance definition.
    let f = (q[3] as f32 - 136.0).exp2();
    [
        (q[0] as f32 + 0.5) * f,
        (q[1] as f32 + 0.5) * f,
        (q[2] as f32 + 0.5) * f,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny flat (non-RLE) Radiance file: width*height solid samples of one RGBE quadruple.
    fn flat_hdr(width: usize, height: usize, q: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n");
        out.extend_from_slice(format!("-Y {height} +X {width}\n").as_bytes());
        for _ in 0..width * height {
            out.extend_from_slice(&q);
        }
        out
    }

    #[test]
    fn a_flat_hdr_decodes_to_its_radiance() {
        // RGBE 128,128,128,129 is 128.5 * 2^-7 ~= 1.004 linear.
        let map = EnvMap::from_hdr(&flat_hdr(32, 16, [128, 128, 128, 129])).expect("decode");
        assert_eq!(map.base().width, 32);
        assert_eq!(map.base().height, 16);
        let s = map.base().px[0];
        assert!((s[0] - 1.004).abs() < 0.01, "{s:?}");
        assert!(map.level_count() > 1, "no mip chain was built");
    }

    #[test]
    fn equirect_coordinates_put_the_sun_where_it_belongs() {
        // +X is the seam at u=0.5 per this convention; +Z is the zenith; -Z the nadir.
        let (u, v) = equirect_uv([1.0, 0.0, 0.0]);
        assert!((u - 0.5).abs() < 1e-4, "u = {u}");
        assert!((v - 0.5).abs() < 1e-4, "v = {v}");
        let (_, v_up) = equirect_uv([0.0, 0.0, 1.0]);
        assert!(v_up < 1e-4, "zenith should be the top row, got v = {v_up}");
        let (_, v_down) = equirect_uv([0.0, 0.0, -1.0]);
        assert!(v_down > 0.999, "nadir should be the bottom row, got v = {v_down}");
    }

    #[test]
    fn a_rough_sample_is_a_blur_of_the_sharp_one() {
        // Half the map bright, half dark: a sharp read sees one or the other, a rough read sees
        // an average. If the mip chain were not consulted, both would return the same number.
        let (w, h) = (64usize, 32usize);
        let mut px = vec![[0.0f32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                px[y * w + x] = if x < w / 2 { [4.0, 4.0, 4.0] } else { [0.0, 0.0, 0.0] };
            }
        }
        let map = EnvMap::with_mips(w, h, px);
        // Direction just inside the bright half, near the boundary.
        let dir = [1.0, -0.02, 0.0];
        let sharp = map.sample(dir, 0.0)[0];
        let rough = map.sample(dir, 0.85)[0];
        assert!(sharp > 2.5, "sharp sample should see the bright half, got {sharp}");
        assert!(
            rough > 0.4 && rough < sharp - 0.5,
            "rough sample should be pulled toward the average: sharp {sharp}, rough {rough}"
        );
    }
}
