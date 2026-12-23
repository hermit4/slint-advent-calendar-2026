//! ツリーの形(メッシュ)を作る。GL には依存せず、`unsafe` も使わない。
//!
//! 頂点 1 つは、位置(x, y)、色(r, g, b)、電飾の位相の `f32` 6 つ。図形は多角形(ファン)の三角形に分けて、
//! インデックスで指す。座標は、ツリー全体が x、y とも -1〜1 に収まるようにしてある。

/// 頂点属性の名前と、その成分の数。並びの順が、シェーダーの属性の位置になる。
///
/// `lamp` は、電飾の頂点では点滅の位相(0 以上)、電飾でない頂点では負の値(`NOT_A_LAMP`)。
pub const ATTRIBUTES: [(&str, i32); 3] = [("position", 2), ("color", 3), ("lamp", 1)];

/// 頂点 1 つあたりの `f32` の数(`ATTRIBUTES` の成分の合計)。
const FLOATS_PER_VERTEX: usize = 6;

const NOT_A_LAMP: f32 = -1.0;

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

/// 位置と色を持つ頂点。
type Vertex = ([f32; 2], [f32; 3]);

#[derive(Default)]
struct Builder {
    mesh_vertices: Vec<f32>,
    mesh_indices: Vec<u16>,
}

impl Builder {
    /// 頂点の並びを、先頭の頂点を共有する三角形のファンとして加える。
    fn polygon(&mut self, points: &[Vertex]) {
        self.fan(points, NOT_A_LAMP);
    }

    fn fan(&mut self, points: &[Vertex], lamp: f32) {
        let base = (self.mesh_vertices.len() / FLOATS_PER_VERTEX) as u16;
        for (position, color) in points {
            self.mesh_vertices.extend_from_slice(position);
            self.mesh_vertices.extend_from_slice(color);
            self.mesh_vertices.push(lamp);
        }
        for i in 1..points.len() as u16 - 1 {
            self.mesh_indices
                .extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }

    /// 電飾(小さなひし形)。色はシェーダーが uniform から決めるので、頂点の色は使わない。
    fn lamp(&mut self, [x, y]: [f32; 2], phase: f32) {
        let unused = [0.0; 3];
        self.fan(
            &[
                ([x, y - 0.07], unused),
                ([x + 0.06, y], unused),
                ([x, y + 0.07], unused),
                ([x - 0.06, y], unused),
            ],
            phase,
        );
    }

    fn finish(self) -> Mesh {
        Mesh {
            vertices: self.mesh_vertices,
            indices: self.mesh_indices,
        }
    }
}

/// 葉の 1 段。下の 2 頂点は暗く、先端は明るくする。
fn tier(
    builder: &mut Builder,
    half_width: f32,
    bottom: f32,
    top: f32,
    dark: [f32; 3],
    light: [f32; 3],
) {
    builder.polygon(&[
        ([-half_width, bottom], dark),
        ([half_width, bottom], dark),
        ([0.0, top], light),
    ]);
}

/// 葉の一番下の段。
fn lowest_tier(builder: &mut Builder) {
    tier(
        builder,
        0.8,
        -0.7,
        -0.1,
        [0.03, 0.30, 0.14],
        [0.12, 0.60, 0.28],
    );
}

/// 幹と 3 段の葉を重ねた、ツリーの全体。奥(下の段)から順に描くので、深度テストは使わない。
pub fn tree() -> Mesh {
    let mut builder = Builder::default();
    // 幹
    let brown = [0.42, 0.26, 0.12];
    builder.polygon(&[
        ([-0.15, -1.0], brown),
        ([0.15, -1.0], brown),
        ([0.15, -0.6], brown),
        ([-0.15, -0.6], brown),
    ]);
    // 葉(上の段ほど明るく、少しずつ小さくする)
    lowest_tier(&mut builder);
    tier(
        &mut builder,
        0.65,
        -0.35,
        0.3,
        [0.04, 0.36, 0.17],
        [0.16, 0.68, 0.32],
    );
    tier(
        &mut builder,
        0.5,
        0.05,
        0.72,
        [0.06, 0.42, 0.2],
        [0.2, 0.74, 0.36],
    );
    // 星
    let gold = [1.0, 0.85, 0.2];
    builder.polygon(&[
        ([0.0, 0.66], gold),
        ([0.14, 0.82], gold),
        ([0.0, 1.0], gold),
        ([-0.14, 0.82], gold),
    ]);
    // 電飾(位相は、番号に無理数に近い数を掛けて、隣どうしがそろわないようにする)
    for (i, position) in LAMPS.into_iter().enumerate() {
        builder.lamp(position, i as f32 * 1.7);
    }
    builder.finish()
}

/// 電飾の位置。
const LAMPS: [[f32; 2]; 9] = [
    [-0.35, -0.5],
    [0.4, -0.45],
    [0.0, -0.4],
    [-0.55, -0.62],
    [-0.2, -0.05],
    [0.25, -0.02],
    [0.0, 0.35],
    [-0.12, 0.2],
    [0.15, 0.5],
];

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

    fn check(mesh: &Mesh) {
        let count = mesh.vertices.len() / mesh.floats_per_vertex();
        assert_eq!(mesh.vertices.len() % mesh.floats_per_vertex(), 0);
        assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
        assert_eq!(mesh.indices.len() % 3, 0);
    }
}
