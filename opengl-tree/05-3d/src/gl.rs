//! OpenGL を直接扱う、このクレートで唯一のモジュール。
//!
//! クレートルートは `#![deny(unsafe_code)]` なので、`unsafe` が書けるのはここだけ
//! (`main.rs` の `mod gl;` に付けた `#[allow(unsafe_code)]` による)。
//!
//! `context_from_api` は `unsafe fn` で、呼び出し側が守る前提を `# Safety` に書いてある。
//! その前提のもとで、次のことは、型と実装で守る。
//! - GL のオブジェクトは `Drop` で解放する(解放には GL コンテキストがカレントである必要がある)。
//! - 描画のために変えた GL のステートは、`StateGuard` が元に戻す。
//! - シェーダーのコンパイルとリンクの失敗は、情報ログ付きの `Err` で返す。
//! - `Scene::new` は、メッシュの整合を、GL を呼ぶ前に確かめ、不正なら `Err` で返す。
//!
//! 一方、型では守れない前提がある。`Gl` と、それから作った値は、GL コンテキストがカレントのとき
//! (Slint の描画コールバックの中)にだけ使うこと。`Rc` は Rust 側の `glow::Context` の寿命を管理するだけで、
//! ネイティブのコンテキストが有効かどうかは保証しない。この前提は、`context_from_api` の
//! `# Safety` として、呼び出し側(`main.rs`)が引き受ける。
//!
//! 対象はネイティブ(デスクトップ)ビルドのみ。glow の `Native*` 型を直接使うため、
//! WebAssembly では動かない。
use std::fmt;
use std::num::NonZeroU32;
use std::rc::Rc;

use glow::HasContext;

use crate::math::Mat4;
use crate::tree::{ATTRIBUTES, Mesh};

/// 共有する GL コンテキスト。オブジェクトは自分の参照を持ち、解放のときに使う。
pub type Gl = Rc<glow::Context>;

/// GL まわりのエラー。
#[derive(Debug)]
pub enum GlError {
    /// オブジェクトの生成に失敗した。
    Create(String),
    /// シェーダーのコンパイルに失敗した。`log` はシェーダーの情報ログ。
    Compile { stage: &'static str, log: String },
    /// プログラムのリンクに失敗した。`log` はプログラムの情報ログ。
    Link { log: String },
    /// シェーダーに期待した uniform が見つからなかった。
    MissingUniform(&'static str),
    /// 描画先に深度バッファがなかった(深度テストが使えない)。
    NoDepthBuffer,
    /// メッシュが、GL に渡してよい形ではなかった(GL は呼んでいない)。
    InvalidMesh(&'static str),
    /// 実行中の GL のバージョンが、このクレートのシェーダーの対象外だった。
    UnsupportedVersion {
        major: u32,
        minor: u32,
        is_embedded: bool,
    },
}

impl fmt::Display for GlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlError::Create(what) => write!(f, "failed to create {what}"),
            GlError::Compile { stage, log } => write!(f, "{stage} shader compile error:\n{log}"),
            GlError::Link { log } => write!(f, "program link error:\n{log}"),
            GlError::InvalidMesh(why) => write!(f, "invalid mesh: {why}"),
            GlError::MissingUniform(name) => write!(f, "uniform `{name}` not found"),
            GlError::NoDepthBuffer => write!(f, "the framebuffer has no depth buffer"),
            GlError::UnsupportedVersion {
                major,
                minor,
                is_embedded,
            } => write!(
                f,
                "{} {major}.{minor} is not supported (OpenGL 3.3 or later, or OpenGL ES 3.0 or later, is required)",
                if *is_embedded { "OpenGL ES" } else { "OpenGL" }
            ),
        }
    }
}

impl std::error::Error for GlError {}

/// Slint が渡した描画 API から、GL の関数をロードして `glow::Context` を作る。OpenGL 以外なら `None`。
///
/// ネイティブの GL コンテキストは作らない。Slint が用意したコンテキストの関数を、
/// Slint が渡したローダー関数で引くだけである。
///
/// # Safety
///
/// - `api` は、Slint の描画コールバックが、いま実行中の呼び出しで渡したものであること。
///   自分で作った `GraphicsAPI`(任意のローダー関数)を渡してはいけない。
/// - 返した `Gl` と、それを使って作ったこのモジュールの値は、Slint のコンテキストがカレントの間
///   (`RenderingSetup` から `RenderingTeardown` までのコールバックの中)にだけ使い、
///   `RenderingTeardown` の中で破棄すること。`Rc` は `glow::Context` の寿命を管理するだけで、
///   ネイティブのコンテキストが有効かどうかは保証しない。
pub unsafe fn context_from_api(api: &slint::GraphicsAPI<'_>) -> Option<Gl> {
    match api {
        slint::GraphicsAPI::NativeOpenGL { get_proc_address } => {
            // SAFETY: 呼び出し側が、この関数の `# Safety` を満たす。つまり `api` は Slint が渡したもので、
            // ローダー関数は、Slint がカレントにしたコンテキストの関数のアドレスを返す。
            Some(Rc::new(unsafe {
                glow::Context::from_loader_function_cstr(|name| get_proc_address(name))
            }))
        }
        _ => None,
    }
}

/// 実行中の GL のバージョンを人が読める形にする(例: `OpenGL 4.5`、`OpenGL ES 3.0`)。
pub fn version_string(gl: &Gl) -> String {
    let v = gl.version();
    format!(
        "{} {}.{}",
        if v.is_embedded { "OpenGL ES" } else { "OpenGL" },
        v.major,
        v.minor
    )
}

// ---------------------------------------------------------------------------
// GL ステートの保存と復元
// ---------------------------------------------------------------------------

/// 描画のために触る GL のステートを保存し、スコープを抜けるときに元へ戻すガード。
///
/// Slint 自身も同じコンテキストで描画するため、こちらが変えたステートを残すと
/// Slint の描画を壊すことがある(Slint の `RenderingState` のドキュメントが、保存と復元を求めている)。
/// 保存するのは次のもの。
/// - カレントのプログラム、頂点配列、`ARRAY_BUFFER` のバインド
/// - クリア色、深度のクリア値
/// - 深度テストの比較関数と、深度バッファへの書き込みの許可
/// - 機能の有効・無効(カリング、深度テスト、シザー、ステンシル、ブレンド)
///
/// `ELEMENT_ARRAY_BUFFER` のバインドは頂点配列に属するので、保存の対象外。
/// ここにないステート(テクスチャのバインド、ビューポートなど)は、変えてはいけない。
pub struct StateGuard<'a> {
    gl: &'a glow::Context,
    program: Option<glow::Program>,
    vao: Option<glow::VertexArray>,
    array_buffer: Option<glow::Buffer>,
    clear_color: [f32; 4],
    clear_depth: f32,
    depth_func: u32,
    depth_mask: bool,
    capabilities: [(u32, bool); 5],
}

const CAPABILITIES: [u32; 5] = [
    glow::CULL_FACE,
    glow::DEPTH_TEST,
    glow::SCISSOR_TEST,
    glow::STENCIL_TEST,
    glow::BLEND,
];

impl<'a> StateGuard<'a> {
    pub fn save(gl: &'a Gl) -> Self {
        let gl: &glow::Context = gl;
        let mut clear_color = [0.0f32; 4];
        // SAFETY: コンテキストはカレントであり、どの呼び出しも状態の読み取りだけ。
        // glow の `Native*` のオブジェクトは `NonZeroU32` を包んでいるので、
        // 名前 0(バインドなし)は `non_zero` で `None` に直している。
        unsafe {
            gl.get_parameter_f32_slice(glow::COLOR_CLEAR_VALUE, &mut clear_color);
            Self {
                gl,
                program: non_zero(gl.get_parameter_i32(glow::CURRENT_PROGRAM))
                    .map(glow::NativeProgram),
                vao: non_zero(gl.get_parameter_i32(glow::VERTEX_ARRAY_BINDING))
                    .map(glow::NativeVertexArray),
                array_buffer: non_zero(gl.get_parameter_i32(glow::ARRAY_BUFFER_BINDING))
                    .map(glow::NativeBuffer),
                clear_color,
                clear_depth: gl.get_parameter_f32(glow::DEPTH_CLEAR_VALUE),
                depth_func: u32::try_from(gl.get_parameter_i32(glow::DEPTH_FUNC))
                    .unwrap_or(glow::LESS),
                depth_mask: gl.get_parameter_bool(glow::DEPTH_WRITEMASK),
                capabilities: CAPABILITIES.map(|cap| (cap, gl.is_enabled(cap))),
            }
        }
    }

    /// 描画に影響する機能(カリング、深度テスト、シザー、ステンシル、ブレンド)をすべて無効にする。
    /// 元の状態は、このガードが破棄されるときに戻る。
    pub fn disable_capabilities(&self) {
        // SAFETY: コンテキストはカレントであり、機能の無効化だけを行う。
        unsafe {
            for cap in CAPABILITIES {
                self.gl.disable(cap);
            }
        }
    }

    /// 深度テストを有効にする(手前にあるものだけが残る)。比較関数と、深度バッファへの書き込みの許可も、
    /// 期待する値にする。元の状態は、このガードが破棄されるときに戻る。
    pub fn enable_depth_test(&self) {
        // SAFETY: コンテキストはカレントであり、深度テストに関するステートの設定だけを行う。
        unsafe {
            self.gl.enable(glow::DEPTH_TEST);
            self.gl.depth_func(glow::LESS);
            self.gl.depth_mask(true);
        }
    }

    /// 色バッファを単色で塗り、深度バッファを最も奥の値(1)にする。
    /// 変更するクリア色と深度のクリア値は、このガードが破棄されるときに戻る。
    pub fn clear(&self, rgba: [f32; 4]) {
        // SAFETY: コンテキストはカレントであり、色バッファと深度バッファのクリアだけを行う。
        unsafe {
            self.gl.clear_color(rgba[0], rgba[1], rgba[2], rgba[3]);
            self.gl.clear_depth_f32(1.0);
            self.gl
                .clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }
}

impl Drop for StateGuard<'_> {
    fn drop(&mut self) {
        // SAFETY: 保存した名前は、保存した時点で有効だったオブジェクトのもの。
        // Slint がその間に削除することはない(同じ描画コールバックの中で使うため)。
        unsafe {
            for (cap, enabled) in self.capabilities {
                if enabled {
                    self.gl.enable(cap);
                } else {
                    self.gl.disable(cap);
                }
            }
            let [r, g, b, a] = self.clear_color;
            self.gl.clear_color(r, g, b, a);
            self.gl.clear_depth_f32(self.clear_depth);
            self.gl.depth_func(self.depth_func);
            self.gl.depth_mask(self.depth_mask);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, self.array_buffer);
            self.gl.bind_vertex_array(self.vao);
            self.gl.use_program(self.program);
        }
    }
}

/// デフォルトのフレームバッファ(Slint のウィンドウの描画先)の深度バッファのビット数。ないときは 0。
///
/// `glow::DEPTH` は、デフォルトのフレームバッファを指すときの指定である。FBO に描画する場合は、
/// `glow::DEPTH_ATTACHMENT` を指定する。このサンプルは、Slint のコールバックの中で、
/// デフォルトのフレームバッファが描画先であることを前提にしている。
pub fn depth_bits(gl: &Gl) -> i32 {
    depth_size(gl, glow::DEPTH)
}

/// `attachment` の深度のビット数。深度のアタッチメントがなければ 0。
///
/// 先にアタッチされているものの種類を問い合わせ、`NONE` なら、サイズは問い合わせない
/// (`NONE` のアタッチメントにサイズを問い合わせると、GL がエラーを返すため)。
fn depth_size(gl: &Gl, attachment: u32) -> i32 {
    // SAFETY: コンテキストはカレントであり、状態の読み取りだけ。
    unsafe {
        let kind = gl.get_framebuffer_attachment_parameter_i32(
            glow::FRAMEBUFFER,
            attachment,
            glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE,
        );
        if kind == glow::NONE as i32 {
            return 0;
        }
        gl.get_framebuffer_attachment_parameter_i32(
            glow::FRAMEBUFFER,
            attachment,
            glow::FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE,
        )
    }
}

fn non_zero(name: i32) -> Option<NonZeroU32> {
    u32::try_from(name).ok().and_then(NonZeroU32::new)
}

// ---------------------------------------------------------------------------
// GL オブジェクト(Drop で解放する)
// ---------------------------------------------------------------------------

/// 頂点シェーダーとフラグメントシェーダーのどちらか。
#[derive(Clone, Copy)]
pub enum Stage {
    Vertex,
    Fragment,
}

impl Stage {
    fn name(self) -> &'static str {
        match self {
            Stage::Vertex => "vertex",
            Stage::Fragment => "fragment",
        }
    }

    fn kind(self) -> u32 {
        match self {
            Stage::Vertex => glow::VERTEX_SHADER,
            Stage::Fragment => glow::FRAGMENT_SHADER,
        }
    }
}

pub struct Shader {
    gl: Gl,
    raw: glow::Shader,
}

impl Shader {
    /// `body` の前に、実行中の GL のバージョンに合う先頭部分を付けてコンパイルする。
    pub fn compile(gl: &Gl, stage: Stage, body: &str) -> Result<Self, GlError> {
        let source = format!("{}{body}", shader_prelude(gl.version())?);
        // SAFETY: コンテキストはカレント。生成した名前は直後に `Self` が所有する。
        unsafe {
            let raw = gl.create_shader(stage.kind()).map_err(GlError::Create)?;
            let shader = Self {
                gl: Rc::clone(gl),
                raw,
            };
            gl.shader_source(raw, &source);
            gl.compile_shader(raw);
            if !gl.get_shader_compile_status(raw) {
                // シェーダーの失敗は、シェーダーの情報ログを読む。
                let log = gl.get_shader_info_log(raw);
                return Err(GlError::Compile {
                    stage: stage.name(),
                    log,
                });
            }
            Ok(shader)
        }
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        // SAFETY: `raw` は `compile` で作った、まだ削除していないシェーダー。
        unsafe { self.gl.delete_shader(self.raw) }
    }
}

pub struct Program {
    gl: Gl,
    raw: glow::Program,
}

impl Program {
    /// 頂点属性を、`attributes` の並びの順に位置 0、1、…へバインドしてリンクする。
    pub fn link(
        gl: &Gl,
        vertex: &Shader,
        fragment: &Shader,
        attributes: &[&str],
    ) -> Result<Self, GlError> {
        // SAFETY: コンテキストはカレント。生成した名前は直後に `Self` が所有する。
        unsafe {
            let raw = gl.create_program().map_err(GlError::Create)?;
            let program = Self {
                gl: Rc::clone(gl),
                raw,
            };
            gl.attach_shader(raw, vertex.raw);
            gl.attach_shader(raw, fragment.raw);
            for (location, name) in (0u32..).zip(attributes) {
                gl.bind_attrib_location(raw, location, name);
            }
            gl.link_program(raw);
            // リンクの後は、シェーダーを外しておく(シェーダー自体は呼び出し側が破棄する)。
            gl.detach_shader(raw, vertex.raw);
            gl.detach_shader(raw, fragment.raw);
            if !gl.get_program_link_status(raw) {
                // プログラムの失敗は、プログラムの情報ログを読む(シェーダーのものとは別)。
                let log = gl.get_program_info_log(raw);
                return Err(GlError::Link { log });
            }
            Ok(program)
        }
    }

    fn uniform(&self, name: &'static str) -> Result<glow::UniformLocation, GlError> {
        // SAFETY: コンテキストはカレントで、`raw` は有効なプログラム。
        unsafe { self.gl.get_uniform_location(self.raw, name) }.ok_or(GlError::MissingUniform(name))
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // SAFETY: `raw` は `link` で作った、まだ削除していないプログラム。
        unsafe { self.gl.delete_program(self.raw) }
    }
}

pub struct Buffer {
    gl: Gl,
    raw: glow::Buffer,
}

impl Buffer {
    /// `target` にバインドして `data` を転送する。バインドは、呼び出し側の `StateGuard` が戻す。
    pub fn new(gl: &Gl, target: u32, data: &[u8]) -> Result<Self, GlError> {
        // SAFETY: コンテキストはカレント。`data` はこの呼び出しの間、有効なバイト列。
        unsafe {
            let raw = gl.create_buffer().map_err(GlError::Create)?;
            let buffer = Self {
                gl: Rc::clone(gl),
                raw,
            };
            gl.bind_buffer(target, Some(raw));
            gl.buffer_data_u8_slice(target, data, glow::STATIC_DRAW);
            Ok(buffer)
        }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: `raw` は `new` で作った、まだ削除していないバッファ。
        unsafe { self.gl.delete_buffer(self.raw) }
    }
}

pub struct VertexArray {
    gl: Gl,
    raw: glow::VertexArray,
}

impl VertexArray {
    pub fn new(gl: &Gl) -> Result<Self, GlError> {
        // SAFETY: コンテキストはカレント。
        let raw = unsafe { gl.create_vertex_array() }.map_err(GlError::Create)?;
        Ok(Self {
            gl: Rc::clone(gl),
            raw,
        })
    }
}

impl Drop for VertexArray {
    fn drop(&mut self) {
        // SAFETY: `raw` は `new` で作った、まだ削除していない頂点配列。
        unsafe { self.gl.delete_vertex_array(self.raw) }
    }
}

// ---------------------------------------------------------------------------
// シェーダーの先頭部分(GL のバージョンに合わせる)
// ---------------------------------------------------------------------------

/// 実行中の GL のバージョンに合わせた `#version` 行を返す。
///
/// 対象は、デスクトップの OpenGL 3.3 以上(`#version 330 core`)と、OpenGL ES 3.0 以上
/// (`#version 300 es`)の 2 つだけ。どちらも `in` / `out` の書き方が同じなので、
/// シェーダーの本体は 1 通りで書ける。それ以外のバージョンは `UnsupportedVersion` で返す。
fn shader_prelude(version: &glow::Version) -> Result<&'static str, GlError> {
    let (major, minor) = (version.major, version.minor);
    if !version.is_embedded && (major, minor) >= (3, 3) {
        Ok("#version 330 core\n")
    } else if version.is_embedded && major >= 3 {
        // ES の mediump は、実装によっては 16 ビット程度の精度しかない。時間のように増え続ける値のために、highp にする。
        Ok("#version 300 es\nprecision highp float;\n")
    } else {
        Err(GlError::UnsupportedVersion {
            major,
            minor,
            is_embedded: version.is_embedded,
        })
    }
}

// ---------------------------------------------------------------------------
// 場面(クリスマスツリー)
// ---------------------------------------------------------------------------

const VERTEX_SHADER: &str = "
in vec3 position;
in vec3 normal;
in vec3 color;
in float lamp;
out vec3 v_color;
out vec3 v_normal;
out float v_lamp;
uniform mat4 u_model;
uniform mat4 u_projection;
void main() {
    v_color = color;
    v_lamp = lamp;
    // モデルの行列は、回転と平行移動だけなので、法線の変換には、その回転の部分(3x3)をそのまま使える。
    v_normal = mat3(u_model) * normal;
    gl_Position = u_projection * u_model * vec4(position, 1.0);
}
";

const FRAGMENT_SHADER: &str = "
in vec3 v_color;
in vec3 v_normal;
in float v_lamp;
out vec4 frag_color;
uniform vec3 u_lamp_color;
uniform float u_time;
uniform float u_blink;
// 光の向き(カメラから見た座標で、物体の側から光源へ向かう向き)。画面の右上の手前から当てる。
const vec3 LIGHT = normalize(vec3(0.4, 0.7, 0.6));
void main() {
    vec3 base = v_color;
    if (v_lamp >= 0.0) {
        // 電飾。自分で光るので、陰は付けない。u_blink が 1 のときは、位相をずらして明るさを揺らす。
        float pulse = 0.5 + 0.5 * sin(u_time * 4.0 + v_lamp);
        base = u_lamp_color * mix(1.0, 0.25 + 0.75 * pulse, u_blink);
    } else {
        // 表と裏を同じように照らす(abs)。陰は、暗くなりすぎないように下限を付ける。
        float diffuse = abs(dot(normalize(v_normal), LIGHT));
        base *= 0.3 + 0.7 * diffuse;
    }
    frag_color = vec4(base, 1.0);
}
";

/// カメラからツリーの中心までの距離と、縦の視野角(ラジアン)。ツリー全体が、縦に収まる値にしてある。
const CAMERA_DISTANCE: f32 = 3.4;
const FOV_Y: f32 = std::f32::consts::FRAC_PI_4;

/// 背景(夜空)の色。
const BACKGROUND: [f32; 4] = [0.04, 0.07, 0.16, 1.0];

/// 1 フレームの描画に必要な値。
pub struct SceneParams {
    /// ウィンドウの幅 / 高さ。図形が引き伸ばされないようにする。
    pub aspect: f32,
    /// ツリーを y 軸まわりに回す角度(ラジアン)。
    pub yaw: f32,
    /// ツリーを x 軸まわりに傾けて、上から見下ろす角度(ラジアン)。
    pub pitch: f32,
    /// 電飾の色(RGB、0〜1)。
    pub lamp_color: [f32; 3],
    /// 電飾を点滅させるか。
    pub blinking: bool,
    /// 点滅の位相に使う経過時間(秒)。
    pub time: f32,
}

/// メッシュ(頂点とインデックス)をインデックス描画する場面。
pub struct Scene {
    // フィールドは宣言順に破棄される。いずれも自分でコンテキストの参照を持つ。
    program: Program,
    vao: VertexArray,
    _vertices: Buffer,
    _indices: Buffer,
    model: glow::UniformLocation,
    projection: glow::UniformLocation,
    lamp_color: glow::UniformLocation,
    time: glow::UniformLocation,
    blink: glow::UniformLocation,
    index_count: i32,
    gl: Gl,
}

impl Scene {
    pub fn new(gl: &Gl, mesh: &Mesh) -> Result<Self, GlError> {
        validate_mesh(mesh)?;
        let vertex = Shader::compile(gl, Stage::Vertex, VERTEX_SHADER)?;
        let fragment = Shader::compile(gl, Stage::Fragment, FRAGMENT_SHADER)?;
        let names = ATTRIBUTES.map(|(name, _)| name);
        let program = Program::link(gl, &vertex, &fragment, &names)?;
        let model = program.uniform("u_model")?;
        let projection = program.uniform("u_projection")?;
        let lamp_color = program.uniform("u_lamp_color")?;
        let time = program.uniform("u_time")?;
        let blink = program.uniform("u_blink")?;

        // 頂点配列とバッファの準備でバインドが変わるので、終わったら元に戻す。
        let _guard = StateGuard::save(gl);
        if depth_bits(gl) == 0 {
            return Err(GlError::NoDepthBuffer);
        }
        let vao = VertexArray::new(gl)?;
        // SAFETY: コンテキストはカレント。頂点配列をバインドしてから、その中でバッファをバインドする。
        // 属性の位置は `Program::link` が `ATTRIBUTES` の並びでバインドしたものと同じ。
        let (vertices, indices) = unsafe {
            gl.bind_vertex_array(Some(vao.raw));
            let vertices = Buffer::new(
                gl,
                glow::ARRAY_BUFFER,
                &to_bytes(&mesh.vertices, f32::to_ne_bytes),
            )?;
            let stride = (mesh.floats_per_vertex() * size_of::<f32>()) as i32;
            let mut offset = 0;
            for (location, (_, size)) in (0u32..).zip(ATTRIBUTES) {
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(location, size, glow::FLOAT, false, stride, offset);
                offset += size * size_of::<f32>() as i32;
            }
            let indices = Buffer::new(
                gl,
                glow::ELEMENT_ARRAY_BUFFER,
                &to_bytes(&mesh.indices, u16::to_ne_bytes),
            )?;
            (vertices, indices)
        };

        Ok(Self {
            program,
            vao,
            _vertices: vertices,
            _indices: indices,
            model,
            projection,
            lamp_color,
            time,
            blink,
            index_count: mesh.indices.len() as i32,
            gl: Rc::clone(gl),
        })
    }

    pub fn draw(&self, params: &SceneParams) {
        let gl: &Gl = &self.gl;
        let guard = StateGuard::save(gl);
        guard.disable_capabilities();
        guard.enable_depth_test();
        guard.clear(BACKGROUND);
        // カメラは、原点から -z の向きを見る。ツリーを、その少し先に置いて、y 軸、x 軸の順に回す。
        let model = Mat4::translation(0.0, 0.0, -CAMERA_DISTANCE)
            * Mat4::rotation_x(params.pitch)
            * Mat4::rotation_y(params.yaw);
        let projection = Mat4::perspective(FOV_Y, params.aspect, 0.1, 20.0);
        // SAFETY: コンテキストはカレントで、使うオブジェクトはどれも `self` が所有していて有効。
        // インデックスの数は `Scene::new` でバッファに転送した長さで、
        // `ELEMENT_ARRAY_BUFFER` は頂点配列にバインドされている。
        unsafe {
            gl.use_program(Some(self.program.raw));
            gl.bind_vertex_array(Some(self.vao.raw));
            gl.uniform_matrix_4_f32_slice(Some(&self.model), false, &model.0);
            gl.uniform_matrix_4_f32_slice(Some(&self.projection), false, &projection.0);
            let [r, g, b] = params.lamp_color;
            gl.uniform_3_f32(Some(&self.lamp_color), r, g, b);
            gl.uniform_1_f32(Some(&self.time), params.time);
            gl.uniform_1_f32(Some(&self.blink), f32::from(params.blinking));
            gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_SHORT, 0);
        }
        // `guard` がここで破棄され、ステートが元に戻る。
    }
}

/// メッシュが、GL に渡してよい形かを確かめる。GL は呼ばない。
///
/// `Mesh` のフィールドは公開されていて、安全なコードから、どんな値でも入れられる。
/// `Scene::new` の `unsafe` は、この検査を通ったメッシュだけを前提にしている。
fn validate_mesh(mesh: &Mesh) -> Result<(), GlError> {
    let stride = mesh.floats_per_vertex();
    let attribute_floats: usize = ATTRIBUTES.iter().map(|&(_, size)| size as usize).sum();
    if stride == 0 || stride != attribute_floats {
        return Err(GlError::InvalidMesh(
            "the vertex size does not match the attributes",
        ));
    }
    if mesh.vertices.is_empty() || mesh.indices.is_empty() {
        return Err(GlError::InvalidMesh("the mesh is empty"));
    }
    if !mesh.vertices.len().is_multiple_of(stride) {
        return Err(GlError::InvalidMesh(
            "the vertex data is not a whole number of vertices",
        ));
    }
    if !mesh.indices.len().is_multiple_of(3) {
        return Err(GlError::InvalidMesh(
            "the indices are not a whole number of triangles",
        ));
    }
    if i32::try_from(mesh.indices.len()).is_err() {
        return Err(GlError::InvalidMesh("too many indices"));
    }
    let vertex_count = mesh.vertices.len() / stride;
    if mesh.indices.iter().any(|&i| usize::from(i) >= vertex_count) {
        return Err(GlError::InvalidMesh("an index points outside the vertices"));
    }
    Ok(())
}

/// 数値の列を、GL に渡すバイト列にする(`unsafe` を使わずに済ませる)。
fn to_bytes<T: Copy, const N: usize>(values: &[T], to: fn(T) -> [u8; N]) -> Vec<u8> {
    values.iter().flat_map(|&v| to(v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(major: u32, minor: u32, is_embedded: bool) -> glow::Version {
        glow::Version {
            major,
            minor,
            is_embedded,
            revision: None,
            vendor_info: String::new(),
        }
    }

    fn good_mesh() -> Mesh {
        let stride: usize = ATTRIBUTES.iter().map(|&(_, size)| size as usize).sum();
        Mesh {
            vertices: vec![0.0; 3 * stride],
            indices: vec![0, 1, 2],
        }
    }

    #[test]
    fn a_well_formed_mesh_is_valid() {
        assert!(validate_mesh(&good_mesh()).is_ok());
    }

    #[test]
    fn an_empty_mesh_is_rejected() {
        let mesh = Mesh {
            vertices: vec![],
            indices: vec![],
        };
        assert!(matches!(validate_mesh(&mesh), Err(GlError::InvalidMesh(_))));
    }

    #[test]
    fn an_index_outside_the_vertices_is_rejected() {
        let mut mesh = good_mesh();
        mesh.indices[0] = 3;
        assert!(matches!(validate_mesh(&mesh), Err(GlError::InvalidMesh(_))));
    }

    #[test]
    fn a_partial_vertex_is_rejected() {
        let mut mesh = good_mesh();
        mesh.vertices.pop();
        assert!(matches!(validate_mesh(&mesh), Err(GlError::InvalidMesh(_))));
    }

    #[test]
    fn indices_that_are_not_triangles_are_rejected() {
        let mut mesh = good_mesh();
        mesh.indices.pop();
        assert!(matches!(validate_mesh(&mesh), Err(GlError::InvalidMesh(_))));
    }

    #[test]
    fn supported_versions_get_a_version_line() {
        assert_eq!(
            shader_prelude(&version(3, 3, false)).unwrap(),
            "#version 330 core\n"
        );
        assert_eq!(
            shader_prelude(&version(4, 5, false)).unwrap(),
            "#version 330 core\n"
        );
        for minor in [0, 2] {
            let prelude = shader_prelude(&version(3, minor, true)).unwrap();
            assert!(prelude.starts_with("#version 300 es"));
        }
    }

    #[test]
    fn older_versions_are_an_error() {
        for (major, minor, is_embedded) in [(2, 1, false), (3, 2, false), (2, 0, true)] {
            let result = shader_prelude(&version(major, minor, is_embedded));
            assert!(matches!(
                result,
                Err(GlError::UnsupportedVersion { major: m, minor: n, is_embedded: e })
                    if (m, n, e) == (major, minor, is_embedded)
            ));
        }
    }
}
