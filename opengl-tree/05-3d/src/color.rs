//! 色相(度)から RGB への変換。GL には依存しない、`unsafe` の無い純粋な関数。

/// 色相 `hue`(度。範囲外は 360 で折り返す)を、彩度 0.85、明度 0.95 の RGB(0〜1)にする。
pub fn hue_to_rgb(hue: f32) -> [f32; 3] {
    const SATURATION: f32 = 0.85;
    const VALUE: f32 = 0.95;

    let sector = hue.rem_euclid(360.0) / 60.0;
    let chroma = VALUE * SATURATION;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = VALUE - chroma;
    [r + m, g + m, b + m]
}

#[cfg(test)]
mod tests {
    use super::hue_to_rgb;

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    #[test]
    fn primary_hues() {
        // 赤、緑、青は、明度 0.95 と、彩度から決まる底上げ 0.95 * (1 - 0.85) = 0.1425 になる。
        assert!(close(hue_to_rgb(0.0), [0.95, 0.1425, 0.1425]));
        assert!(close(hue_to_rgb(120.0), [0.1425, 0.95, 0.1425]));
        assert!(close(hue_to_rgb(240.0), [0.1425, 0.1425, 0.95]));
    }

    #[test]
    fn wraps_around() {
        assert!(close(hue_to_rgb(360.0), hue_to_rgb(0.0)));
        assert!(close(hue_to_rgb(-120.0), hue_to_rgb(240.0)));
    }
}
