//! 行列とベクトルの計算。GL には依存せず、`unsafe` も使わない。
//!
//! 行列は、GL にそのまま渡せる列優先(1 列ずつ並べた)の 16 個の `f32`。
//! 座標系は右手系で、カメラは原点から -z の向きを見る(OpenGL の通常の約束)。
use std::ops::Mul;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub fn translation(x: f32, y: f32, z: f32) -> Self {
        #[rustfmt::skip]
        let m = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            x,   y,   z,   1.0,
        ];
        Self(m)
    }

    /// x 軸まわりの回転(ラジアン)。
    pub fn rotation_x(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        #[rustfmt::skip]
        let m = [
            1.0, 0.0, 0.0, 0.0,
            0.0, c,   s,   0.0,
            0.0, -s,  c,   0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        Self(m)
    }

    /// y 軸まわりの回転(ラジアン)。
    pub fn rotation_y(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        #[rustfmt::skip]
        let m = [
            c,   0.0, -s,  0.0,
            0.0, 1.0, 0.0, 0.0,
            s,   0.0, c,   0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        Self(m)
    }

    /// 透視投影。`fov_y` は縦の視野角(ラジアン)、`aspect` は幅 / 高さ。
    /// 手前の面 `near` が深度 -1、奥の面 `far` が深度 1 になる。
    pub fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_y / 2.0).tan();
        let depth = near - far;
        #[rustfmt::skip]
        let m = [
            f / aspect, 0.0, 0.0,                    0.0,
            0.0,        f,   0.0,                    0.0,
            0.0,        0.0, (far + near) / depth,   -1.0,
            0.0,        0.0, 2.0 * far * near / depth, 0.0,
        ];
        Self(m)
    }
}

impl Mul for Mat4 {
    type Output = Mat4;

    /// `self * rhs`。右の行列の変換を先に行い、その後に左の行列の変換を行う。
    fn mul(self, rhs: Mat4) -> Mat4 {
        let (a, b) = (self.0, rhs.0);
        let mut out = [0.0; 16];
        for col in 0..4 {
            for row in 0..4 {
                out[col * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum();
            }
        }
        Mat4(out)
    }
}

pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 長さを 1 にする。長さが 0 のときは、そのまま返す。
pub fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        v
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    /// 点 (x, y, z, 1) を行列で変換する。
    fn apply(m: Mat4, [x, y, z]: [f32; 3]) -> [f32; 4] {
        let v = [x, y, z, 1.0];
        std::array::from_fn(|row| (0..4).map(|col| m.0[col * 4 + row] * v[col]).sum())
    }

    fn assert_close(actual: &[f32], expected: &[f32]) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-5, "{actual:?} != {expected:?}");
        }
    }

    #[test]
    fn rotation_y_turns_x_towards_minus_z() {
        let p = apply(Mat4::rotation_y(FRAC_PI_2), [1.0, 0.0, 0.0]);
        assert_close(&p, &[0.0, 0.0, -1.0, 1.0]);
    }

    #[test]
    fn rotation_x_turns_y_towards_z() {
        let p = apply(Mat4::rotation_x(FRAC_PI_2), [0.0, 1.0, 0.0]);
        assert_close(&p, &[0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn the_right_matrix_is_applied_first() {
        let m = Mat4::translation(0.0, 0.0, -5.0) * Mat4::rotation_y(FRAC_PI_2);
        let p = apply(m, [1.0, 0.0, 0.0]);
        assert_close(&p, &[0.0, 0.0, -6.0, 1.0]);
    }

    #[test]
    fn perspective_maps_the_near_and_far_planes_to_minus_one_and_one() {
        let m = Mat4::perspective(FRAC_PI_2, 1.0, 0.5, 10.0);
        for (z, expected) in [(-0.5, -1.0), (-10.0, 1.0)] {
            let [_, _, zc, w] = apply(m, [0.0, 0.0, z]);
            assert!((zc / w - expected).abs() < 1e-5);
        }
    }

    #[test]
    fn a_point_at_the_edge_of_the_view_lands_on_the_edge_of_the_screen() {
        // 視野角 90 度なら、距離 d の位置の高さ d が、画面の上端になる。
        let m = Mat4::perspective(FRAC_PI_2, 1.0, 0.1, 10.0);
        let [_, y, _, w] = apply(m, [0.0, 2.0, -2.0]);
        assert!((y / w - 1.0).abs() < 1e-5);
    }

    #[test]
    fn normalize_gives_a_unit_vector() {
        let n = normalize(cross([2.0, 0.0, 0.0], [0.0, 3.0, 0.0]));
        assert_close(&n, &[0.0, 0.0, 1.0]);
        assert_eq!(normalize([0.0; 3]), [0.0; 3]);
    }
}
