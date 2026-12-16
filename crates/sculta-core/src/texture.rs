//! A small PNG decoder, enough for glTF image payloads and for textures authored
//! alongside a model.
//!
//! The renderer has always carried glTF images as their *encoded* bytes (see
//! `mesh::Texture`), which is right: the file stays byte-identical and nothing is
//! decoded that no camera asks for. What was missing is the decode half. This
//! module is that half: RFC 2083 chunk parsing, RFC 1951 inflate, and the five PNG
//! scanline filters.
//!
//! Deliberately narrow: 8-bit samples, no interlacing, colour types 0/2/3/4/6. Those
//! four restrictions cover every texture a glTF exporter produces in practice, and
//! each one that is not supported fails with a message naming the field rather than
//! returning a wrong image.

/// A decoded image, always 8-bit RGBA with straight (un-premultiplied) alpha.
///
/// Straight alpha, not premultiplied: the shading path multiplies by alpha only when
/// it composites, and glTF specifies straight alpha.
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Image {
    pub fn new(width: usize, height: usize, rgba: Vec<u8>) -> Self {
        Self {
            width,
            height,
            rgba,
        }
    }

    /// Bilinear sample in sRGB space with repeat wrapping.
    ///
    /// Repeat rather than clamp: tiling detail maps over a large plate is the common
    /// case, and a clamp would smear the edge texel across everything outside 0..1.
    /// Sampling happens before the linear conversion on purpose - filtering texture
    /// data in sRGB is what every authoring tool does, and matching them is worth
    /// more than the small error in dark texels.
    pub fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 {
            return [1.0, 1.0, 1.0, 1.0];
        }
        let fu = u - u.floor();
        let fv = v - v.floor();
        let x = fu * self.width as f32 - 0.5;
        let y = fv * self.height as f32 - 0.5;
        let x0 = x.floor();
        let y0 = y.floor();
        let fx = x - x0;
        let fy = y - y0;
        let wrap = |i: i64, n: usize| -> usize {
            let n = n as i64;
            (((i % n) + n) % n) as usize
        };
        let xi0 = wrap(x0 as i64, self.width);
        let xi1 = wrap(x0 as i64 + 1, self.width);
        let yi0 = wrap(y0 as i64, self.height);
        let yi1 = wrap(y0 as i64 + 1, self.height);
        let texel = |xi: usize, yi: usize| -> [f32; 4] {
            let i = (yi * self.width + xi) * 4;
            [
                f32::from(self.rgba[i]) / 255.0,
                f32::from(self.rgba[i + 1]) / 255.0,
                f32::from(self.rgba[i + 2]) / 255.0,
                f32::from(self.rgba[i + 3]) / 255.0,
            ]
        };
        let (c00, c10) = (texel(xi0, yi0), texel(xi1, yi0));
        let (c01, c11) = (texel(xi0, yi1), texel(xi1, yi1));
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            let top = c00[i] + (c10[i] - c00[i]) * fx;
            let bottom = c01[i] + (c11[i] - c01[i]) * fx;
            out[i] = top + (bottom - top) * fy;
        }
        out
    }
}

pub fn decode_png(bytes: &[u8]) -> Result<Image, String> {
    const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if bytes.len() < 8 || bytes[..8] != SIGNATURE {
        return Err("not a PNG: bad signature".to_string());
    }
    let mut pos = 8usize;
    let mut header: Option<(usize, usize, u8, u8, u8)> = None;
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut trns: Option<Vec<u8>> = None;
    let mut idat: Vec<u8> = Vec::new();
    let mut saw_end = false;

    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes(
            bytes[pos..pos + 4]
                .try_into()
                .map_err(|_| "truncated chunk length".to_string())?,
        ) as usize;
        let tag = &bytes[pos + 4..pos + 8];
        let start = pos + 8;
        let end = start.checked_add(len).ok_or("chunk length overflow")?;
        if end + 4 > bytes.len() {
            return Err("truncated chunk".to_string());
        }
        let data = &bytes[start..end];
        pos = end + 4; // skip CRC
        match tag {
            b"IHDR" => {
                if len != 13 {
                    return Err("IHDR must be 13 bytes".to_string());
                }
                let width = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
                let height = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
                let depth = data[8];
                let color = data[9];
                let interlace = data[12];
                if width == 0 || height == 0 {
                    return Err("zero-sized image".to_string());
                }
                header = Some((width, height, depth, color, interlace));
            }
            b"PLTE" => {
                palette = data
                    .chunks_exact(3)
                    .map(|c| [c[0], c[1], c[2]])
                    .collect();
            }
            b"tRNS" => trns = Some(data.to_vec()),
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => {
                saw_end = true;
                break;
            }
            _ => {}
        }
    }
    if !saw_end {
        return Err("missing IEND".to_string());
    }
    let (width, height, depth, color, interlace) =
        header.ok_or_else(|| "missing IHDR".to_string())?;
    if depth != 8 {
        return Err(format!("unsupported bit depth {depth}, only 8-bit is supported"));
    }
    if interlace != 0 {
        return Err("interlaced PNG is not supported".to_string());
    }
    let channels = match color {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        other => return Err(format!("unsupported PNG colour type {other}")),
    };
    if color == 3 && palette.is_empty() {
        return Err("palette image without PLTE".to_string());
    }

    let raw = inflate(&idat)?;
    let stride = width * channels;
    let expected = (stride + 1) * height;
    if raw.len() < expected {
        return Err(format!(
            "decompressed {} bytes, expected {expected}",
            raw.len()
        ));
    }

    let mut pixels = vec![0u8; stride * height];
    let mut prev = vec![0u8; stride];
    for y in 0..height {
        let row_start = y * (stride + 1);
        let filter = raw[row_start];
        let src = &raw[row_start + 1..row_start + 1 + stride];
        let mut cur = vec![0u8; stride];
        for x in 0..stride {
            let a = if x >= channels { cur[x - channels] } else { 0 };
            let b = prev[x];
            let c = if x >= channels { prev[x - channels] } else { 0 };
            cur[x] = match filter {
                0 => src[x],
                1 => src[x].wrapping_add(a),
                2 => src[x].wrapping_add(b),
                3 => src[x].wrapping_add(((u16::from(a) + u16::from(b)) / 2) as u8),
                4 => {
                    let p = i16::from(a) + i16::from(b) - i16::from(c);
                    let pa = (p - i16::from(a)).abs();
                    let pb = (p - i16::from(b)).abs();
                    let pc = (p - i16::from(c)).abs();
                    let pred = if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    };
                    src[x].wrapping_add(pred)
                }
                other => return Err(format!("bad PNG filter {other} on row {y}")),
            };
        }
        pixels[y * stride..(y + 1) * stride].copy_from_slice(&cur);
        prev = cur;
    }

    let mut rgba = vec![255u8; width * height * 4];
    for i in 0..width * height {
        let s = &pixels[i * channels..i * channels + channels];
        let d = &mut rgba[i * 4..i * 4 + 4];
        match color {
            0 => {
                d[0] = s[0];
                d[1] = s[0];
                d[2] = s[0];
                d[3] = 255;
            }
            2 => {
                d[0] = s[0];
                d[1] = s[1];
                d[2] = s[2];
                d[3] = 255;
            }
            3 => {
                let idx = s[0] as usize;
                let rgb = palette.get(idx).copied().unwrap_or([255, 0, 255]);
                d[0] = rgb[0];
                d[1] = rgb[1];
                d[2] = rgb[2];
                d[3] = trns
                    .as_ref()
                    .and_then(|t| t.get(idx))
                    .copied()
                    .unwrap_or(255);
            }
            4 => {
                d[0] = s[0];
                d[1] = s[0];
                d[2] = s[0];
                d[3] = s[1];
            }
            _ => {
                d[0] = s[0];
                d[1] = s[1];
                d[2] = s[2];
                d[3] = s[3];
            }
        }
    }
    Ok(Image::new(width, height, rgba))
}

// ---------------------------------------------------------------------------
// RFC 1951 inflate.
// ---------------------------------------------------------------------------

struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }

    fn read_bit(&mut self) -> Result<u32, String> {
        let byte = *self.data.get(self.bit / 8).ok_or("deflate stream ended")?;
        let v = u32::from((byte >> (self.bit % 8)) & 1);
        self.bit += 1;
        Ok(v)
    }

    /// LSB-first, as deflate stores both stored-block fields and extra bits.
    fn read(&mut self, n: u8) -> Result<u32, String> {
        let mut v = 0u32;
        for i in 0..n {
            v |= self.read_bit()? << i;
        }
        Ok(v)
    }

    fn align(&mut self) {
        self.bit = (self.bit + 7) / 8 * 8;
    }

    fn byte_pos(&self) -> usize {
        self.bit / 8
    }
}

struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Self, String> {
        let mut counts = [0u16; 16];
        for &l in lengths {
            if l > 15 {
                return Err("huffman code too long".to_string());
            }
            counts[usize::from(l)] += 1;
        }
        counts[0] = 0;
        let mut offsets = [0u16; 16];
        for i in 1..16 {
            offsets[i] = offsets[i - 1] + counts[i - 1];
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 {
                symbols[usize::from(offsets[usize::from(l)])] = sym as u16;
                offsets[usize::from(l)] += 1;
            }
        }
        Ok(Self { counts, symbols })
    }

    fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, String> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        for len in 1..=15usize {
            code |= br.read_bit()? as i32;
            let count = i32::from(self.counts[len]);
            if code - first < count {
                let i = (index + (code - first)) as usize;
                return self
                    .symbols
                    .get(i)
                    .copied()
                    .ok_or_else(|| "huffman symbol out of range".to_string());
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("invalid huffman code".to_string())
    }
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

pub fn inflate(data: &[u8]) -> Result<Vec<u8>, String> {
    // Skip the two-byte zlib header when present (CMF/FLG with the 0x78 marker).
    let body = if data.len() > 2 && data[0] & 0x0f == 8 {
        &data[2..]
    } else {
        data
    };
    let mut br = BitReader::new(body);
    let mut out = Vec::new();
    loop {
        let last = br.read(1)?;
        match br.read(2)? {
            0 => {
                br.align();
                let p = br.byte_pos();
                if p + 4 > body.len() {
                    return Err("truncated stored block".to_string());
                }
                let len = u16::from_le_bytes([body[p], body[p + 1]]) as usize;
                let start = p + 4;
                if start + len > body.len() {
                    return Err("stored block runs past the stream".to_string());
                }
                out.extend_from_slice(&body[start..start + len]);
                br.bit = (start + len) * 8;
            }
            1 => {
                let mut lengths = [0u8; 288];
                for (i, l) in lengths.iter_mut().enumerate() {
                    *l = match i {
                        0..=143 => 8,
                        144..=255 => 9,
                        256..=279 => 7,
                        _ => 8,
                    };
                }
                let lit = Huffman::new(&lengths)?;
                let dist = Huffman::new(&[5u8; 30])?;
                inflate_block(&mut br, &lit, &dist, &mut out)?;
            }
            2 => {
                let hlit = br.read(5)? as usize + 257;
                let hdist = br.read(5)? as usize + 1;
                let hclen = br.read(4)? as usize + 4;
                const ORDER: [usize; 19] = [
                    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
                ];
                let mut code_lengths = [0u8; 19];
                for &slot in ORDER.iter().take(hclen) {
                    code_lengths[slot] = br.read(3)? as u8;
                }
                let clh = Huffman::new(&code_lengths)?;
                let total = hlit + hdist;
                let mut lengths = vec![0u8; total];
                let mut i = 0usize;
                while i < total {
                    let sym = clh.decode(&mut br)?;
                    match sym {
                        0..=15 => {
                            lengths[i] = sym as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return Err("repeat with no previous length".to_string());
                            }
                            let prev = lengths[i - 1];
                            let times = 3 + br.read(2)? as usize;
                            for _ in 0..times {
                                if i >= total {
                                    return Err("code length repeat overruns".to_string());
                                }
                                lengths[i] = prev;
                                i += 1;
                            }
                        }
                        17 => {
                            let times = 3 + br.read(3)? as usize;
                            i += times;
                        }
                        18 => {
                            let times = 11 + br.read(7)? as usize;
                            i += times;
                        }
                        other => return Err(format!("bad code length symbol {other}")),
                    }
                }
                if i != total {
                    return Err("code length run overran its table".to_string());
                }
                let lit = Huffman::new(&lengths[..hlit])?;
                let dist = Huffman::new(&lengths[hlit..])?;
                inflate_block(&mut br, &lit, &dist, &mut out)?;
            }
            _ => return Err("invalid deflate block type".to_string()),
        }
        if last == 1 {
            break;
        }
    }
    Ok(out)
}

fn inflate_block(
    br: &mut BitReader<'_>,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    loop {
        let sym = lit.decode(br)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            257..=285 => {
                let idx = sym as usize - 257;
                let len = usize::from(LENGTH_BASE[idx]) + br.read(LENGTH_EXTRA[idx])? as usize;
                let dsym = dist.decode(br)? as usize;
                if dsym >= 30 {
                    return Err("invalid distance symbol".to_string());
                }
                let d = usize::from(DIST_BASE[dsym]) + br.read(DIST_EXTRA[dsym])? as usize;
                if d > out.len() {
                    return Err("distance runs before the start of the output".to_string());
                }
                let start = out.len() - d;
                for k in 0..len {
                    let b = out[start + k];
                    out.push(b);
                }
            }
            other => return Err(format!("invalid literal symbol {other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_samples_bilinearly_and_wraps() {
        // Two texels side by side: black then white.
        let img = Image::new(2, 1, vec![0, 0, 0, 255, 255, 255, 255, 255]);
        // Texel centres sit at u = 0.25 and u = 0.75, so u = 0.5 is the seam between
        // them and must come out halfway.
        let mid = img.sample(0.5, 0.5);
        assert!((mid[0] - 0.5).abs() < 0.05, "seam should be grey: {mid:?}");
        // u = 1.5 must wrap to u = 0.5, not clamp to the right edge.
        let wrapped = img.sample(1.5, 0.5);
        assert!((wrapped[0] - mid[0]).abs() < 1e-6, "{wrapped:?} != {mid:?}");
    }

    #[test]
    fn inflate_reads_a_stored_block() {
        // zlib header, one final stored block, "abc", adler32 omitted.
        let mut data = vec![0x78, 0x01, 0x01, 0x03, 0x00, 0xfc, 0xff, b'a', b'b', b'c'];
        data.push(0);
        let out = inflate(&data).expect("stored block");
        assert_eq!(&out, b"abc");
    }
}
