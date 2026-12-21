
#[inline]
pub(super) fn read_pixel(surface: &Surface, x: u32, y: u32) -> u32 {
    let bytes = surface.format.bytes() as usize;
    let offset = (y * surface.pitch + x * bytes as u32) as usize;
    let p = &surface.pixels[offset..offset + bytes];

    match bytes {
        1 => u32::from(p[0]),
        2 => u32::from(u16::from_le_bytes([p[0], p[1]])),
        3 => u32::from(p[0])
            | (u32::from(p[1]) << 8)
            | (u32::from(p[2]) << 16),
        4 => u32::from_le_bytes([p[0], p[1], p[2], p[3]]),
        _ => unreachable!("unsupported pixel size"),
    }
}
