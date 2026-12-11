pub fn blend_color_channel(from: u8, to: u8, progress: f32) -> u8 {
    (from as f32 + (to as f32 - from as f32) * progress).round() as u8
}
