pub fn glyph(ch: char, style: usize) -> (f32, f32) {
    let n = if ch.is_ascii_graphic() || ch == ' ' {
        style * 96 + ch as usize - 32
    } else {
        288 + include_str!("../assets/fonts/jp.txt")
            .chars()
            .position(|c| c == ch)
            .unwrap_or(0)
    };
    ((n % 32) as f32, (n / 32) as f32)
}
