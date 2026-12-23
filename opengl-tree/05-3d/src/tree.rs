//! ツリーの形(メッシュ)を作る。GL には依存せず、`unsafe` も使わない。
//!
//! 頂点 1 つは、位置(x, y, z)、法線(x, y, z)、色(r, g, b)、電飾の位相の `f32` 10 個。
//! ツリーは y 軸を中心にした立体で、y は -1〜1、x と z は -0.8〜0.8 に収まる。
//! 図形は三角形に分けて、インデックスで指す。

use std::f32::consts::TAU;

use crate::math::{cross, normalize, sub};

/// 頂点属性の名前と、その成分の数。並びの順が、シェーダーの属性の位置になる。
///
/// `lamp` は、電飾の頂点では点滅の位相(0 以上)、電飾でない頂点では負の値(`NOT_A_LAMP`)。
pub const ATTRIBUTES: [(&str, i32); 4] =
    [("position", 3), ("normal", 3), ("color", 3), ("lamp", 1)];

/// 頂点 1 つあたりの `f32` の数(`ATTRIBUTES` の成分の合計)。
const FLOATS_PER_VERTEX: usize = 10;

const NOT_A_LAMP: f32 = -1.0;

/// 円(円錐の底、幹)の分割数。
const SEGMENTS: usize = 24;

pub struct Mesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
}

impl Mesh {
    /// 頂点 1 つあたりの `f32` の数。
    pub fn floats_per_vertex(&self) -> usize {
        FLOATS_PER_VERTEX
    }
}

#[derive(Default)]
struct Builder {
    vertices: Vec<f32>,
    indices: Vec<u16>,
}

impl Builder {
    /// 頂点を 1 つ加えて、そのインデックスを返す。
    fn vertex(&mut self, position: [f32; 3], normal: [f32; 3], color: [f32; 3], lamp: f32) -> u16 {
        let index = (self.vertices.len() / FLOATS_PER_VERTEX) as u16;
        self.vertices.extend_from_slice(&position);
        self.vertices.extend_from_slice(&normal);
        self.vertices.extend_from_slice(&color);
        self.vertices.push(lamp);
        index
    }

    fn triangle(&mut self, a: u16, b: u16, c: u16) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    /// 面の法線が 1 つに決まる三角形(頂点は共有しない)。
    fn flat_triangle(&mut self, points: [[f32; 3]; 3], color: [f32; 3], lamp: f32) {
        let normal = normalize(cross(sub(points[1], points[0]), sub(points[2], points[0])));
        let [a, b, c] = points.map(|p| self.vertex(p, normal, color, lamp));
        self.triangle(a, b, c);
    }

    /// 円錐の側面と底。底は暗く、先端は明るくする。法線は、側面をなめらかに照らすように、底の円周の向きに合わせる。
    fn cone(&mut self, radius: f32, bottom: f32, top: f32, dark: [f32; 3], light: [f32; 3]) {
        let height = top - bottom;
        let side_normal =
            |angle: f32| normalize([height * angle.cos(), radius, height * angle.sin()]);
        let ring: Vec<u16> = (0..SEGMENTS)
            .map(|i| {
                let angle = TAU * i as f32 / SEGMENTS as f32;
                let position = [radius * angle.cos(), bottom, radius * angle.sin()];
                self.vertex(position, side_normal(angle), dark, NOT_A_LAMP)
            })
            .collect();
        for i in 0..SEGMENTS {
            // 先端は、三角形ごとに別の頂点にして、その三角形の真ん中の向きの法線を付ける。
            let middle = TAU * (i as f32 + 0.5) / SEGMENTS as f32;
            let apex = self.vertex([0.0, top, 0.0], side_normal(middle), light, NOT_A_LAMP);
            self.triangle(ring[i], ring[(i + 1) % SEGMENTS], apex);
        }
        self.disc(radius, bottom, dark);
    }

    /// 下を向く円盤(円錐や円柱の底)。
    fn disc(&mut self, radius: f32, y: f32, color: [f32; 3]) {
        let down = [0.0, -1.0, 0.0];
        let center = self.vertex([0.0, y, 0.0], down, color, NOT_A_LAMP);
        let ring: Vec<u16> = (0..SEGMENTS)
            .map(|i| {
                let angle = TAU * i as f32 / SEGMENTS as f32;
                let position = [radius * angle.cos(), y, radius * angle.sin()];
                self.vertex(position, down, color, NOT_A_LAMP)
            })
            .collect();
        for i in 0..SEGMENTS {
            self.triangle(center, ring[i], ring[(i + 1) % SEGMENTS]);
        }
    }

    /// 円柱(幹)。側面と、下の底。
    fn cylinder(&mut self, radius: f32, bottom: f32, top: f32, color: [f32; 3]) {
        let mut ring = |y: f32| -> Vec<u16> {
            (0..SEGMENTS)
                .map(|i| {
                    let angle = TAU * i as f32 / SEGMENTS as f32;
                    let (s, c) = angle.sin_cos();
                    self.vertex([radius * c, y, radius * s], [c, 0.0, s], color, NOT_A_LAMP)
                })
                .collect()
        };
        let (low, high) = (ring(bottom), ring(top));
        for i in 0..SEGMENTS {
            let next = (i + 1) % SEGMENTS;
            self.triangle(low[i], low[next], high[i]);
            self.triangle(low[next], high[next], high[i]);
        }
        self.disc(radius, bottom, color);
    }

    /// 正八面体(星と電飾)。8 つの面を、それぞれ平らに照らす。
    fn octahedron(&mut self, center: [f32; 3], radius: f32, color: [f32; 3], lamp: f32) {
        let [cx, cy, cz] = center;
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                for sz in [-1.0, 1.0] {
                    self.flat_triangle(
                        [
                            [cx + sx * radius, cy, cz],
                            [cx, cy + sy * radius, cz],
                            [cx, cy, cz + sz * radius],
                        ],
                        color,
                        lamp,
                    );
                }
            }
        }
    }

    fn finish(self) -> Mesh {
        Mesh {
            vertices: self.vertices,
            indices: self.indices,
        }
    }
}

/// 葉の 1 段(円錐)。
struct Tier {
    radius: f32,
    bottom: f32,
    top: f32,
    dark: [f32; 3],
    light: [f32; 3],
}

/// 下の段から順に。上の段ほど明るく、少しずつ小さい。
const TIERS: [Tier; 3] = [
    Tier {
        radius: 0.8,
        bottom: -0.55,
        top: 0.0,
        dark: [0.03, 0.30, 0.14],
        light: [0.12, 0.60, 0.28],
    },
    Tier {
        radius: 0.65,
        bottom: -0.2,
        top: 0.42,
        dark: [0.04, 0.36, 0.17],
        light: [0.16, 0.68, 0.32],
    },
    Tier {
        radius: 0.5,
        bottom: 0.15,
        top: 0.75,
        dark: [0.06, 0.42, 0.2],
        light: [0.2, 0.74, 0.36],
    },
];

const LAMP_COUNT: usize = 15;

/// 電飾の位置。段を順に回り、高さと向きを少しずつずらして、円錐の表面のすぐ外側に置く。
fn lamp_position(index: usize) -> [f32; 3] {
    let tier = &TIERS[index % TIERS.len()];
    let t = 0.2 + 0.15 * (index / TIERS.len()) as f32;
    let angle = index as f32 * 2.4;
    let radius = tier.radius * (1.0 - t) + 0.03;
    [
        radius * angle.cos(),
        tier.bottom + t * (tier.top - tier.bottom),
        radius * angle.sin(),
    ]
}

/// 幹、3 段の葉、星、電飾でできた、ツリーの全体。奥行きは、深度テストで決まる。
pub fn tree() -> Mesh {
    let mut builder = Builder::default();
    builder.cylinder(0.15, -1.0, -0.5, [0.42, 0.26, 0.12]);
    for tier in &TIERS {
        builder.cone(tier.radius, tier.bottom, tier.top, tier.dark, tier.light);
    }
    builder.octahedron([0.0, 0.85, 0.0], 0.15, [1.0, 0.85, 0.2], NOT_A_LAMP);
    // 位相は、番号に無理数に近い数を掛けて、隣どうしがそろわないようにする。
    for index in 0..LAMP_COUNT {
        builder.octahedron(lamp_position(index), 0.05, [0.0; 3], index as f32 * 1.7);
    }
    builder.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_point_at_existing_vertices() {
        check(&tree());
    }

    #[test]
    fn the_stride_matches_the_attributes() {
        let sum: i32 = ATTRIBUTES.iter().map(|&(_, size)| size).sum();
        assert_eq!(sum as usize, FLOATS_PER_VERTEX);
    }

    #[test]
    fn the_vertex_count_fits_in_a_u16_index() {
        let mesh = tree();
        assert!(mesh.vertices.len() / mesh.floats_per_vertex() <= usize::from(u16::MAX));
    }

    #[test]
    fn every_normal_has_unit_length() {
        let mesh = tree();
        for vertex in mesh.vertices.chunks(FLOATS_PER_VERTEX) {
            let [nx, ny, nz] = [vertex[3], vertex[4], vertex[5]];
            let len = (nx * nx + ny * ny + nz * nz).sqrt();
            assert!((len - 1.0).abs() < 1e-4, "{vertex:?}");
        }
    }

    #[test]
    fn the_tree_fits_in_the_documented_box() {
        let mesh = tree();
        for vertex in mesh.vertices.chunks(FLOATS_PER_VERTEX) {
            let [x, y, z] = [vertex[0], vertex[1], vertex[2]];
            assert!(
                x.abs() <= 0.8 && z.abs() <= 0.8 && y.abs() <= 1.0,
                "{vertex:?}"
            );
        }
    }

    #[test]
    fn lamps_are_marked_and_the_rest_is_not() {
        let mesh = tree();
        let lamps = mesh
            .vertices
            .chunks(FLOATS_PER_VERTEX)
            .filter(|vertex| vertex[9] >= 0.0)
            .count();
        // 正八面体は、8 つの面にそれぞれ 3 頂点。
        assert_eq!(lamps, LAMP_COUNT * 8 * 3);
    }

    fn check(mesh: &Mesh) {
        let count = mesh.vertices.len() / mesh.floats_per_vertex();
        assert_eq!(mesh.vertices.len() % mesh.floats_per_vertex(), 0);
        assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
        assert_eq!(mesh.indices.len() % 3, 0);
    }
}
