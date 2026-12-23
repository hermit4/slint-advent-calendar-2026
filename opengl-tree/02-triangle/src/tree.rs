//! ツリーの形(メッシュ)を作る。GL には依存せず、`unsafe` も使わない。
//!
//! 頂点 1 つは、位置(x, y)と色(r, g, b)の `f32` 5 つ。図形は多角形(ファン)の三角形に分けて、
//! インデックスで指す。座標は、ツリー全体が x、y とも -1〜1 に収まるようにしてある。

/// 頂点属性の名前と、その成分の数。並びの順が、シェーダーの属性の位置になる。
pub const ATTRIBUTES: [(&str, i32); 2] = [("position", 2), ("color", 3)];

pub struct Mesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
}

impl Mesh {
    /// 頂点 1 つあたりの `f32` の数。
    pub fn floats_per_vertex(&self) -> usize {
        ATTRIBUTES.iter().map(|&(_, size)| size as usize).sum()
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
        let base = (self.mesh_vertices.len() / 5) as u16;
        for (position, color) in points {
            self.mesh_vertices.extend_from_slice(position);
            self.mesh_vertices.extend_from_slice(color);
        }
        for i in 1..points.len() as u16 - 1 {
            self.mesh_indices
                .extend_from_slice(&[base, base + i, base + i + 1]);
        }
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

/// 三角形 1 枚(ツリーの一番下の段)。
pub fn triangle() -> Mesh {
    let mut builder = Builder::default();
    tier(
        &mut builder,
        0.8,
        -0.7,
        -0.1,
        [0.03, 0.30, 0.14],
        [0.12, 0.60, 0.28],
    );
    builder.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_point_at_existing_vertices() {
        let mesh = triangle();
        let count = mesh.vertices.len() / mesh.floats_per_vertex();
        assert_eq!(mesh.vertices.len() % mesh.floats_per_vertex(), 0);
        assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
        assert_eq!(mesh.indices.len() % 3, 0);
    }
}
