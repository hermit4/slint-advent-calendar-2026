//! OpenGL を直接扱う、このクレートで唯一のモジュール。
//!
//! クレートルートは `#![deny(unsafe_code)]` なので、`unsafe` が書けるのはここだけ
//! (`main.rs` の `mod gl;` に付けた `#[allow(unsafe_code)]` による)。
use std::rc::Rc;

use glow::HasContext;

/// 共有する GL コンテキスト。
pub type Gl = Rc<glow::Context>;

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

/// 色バッファを単色で塗る。変更するクリア色は、終わる前に元へ戻す。
pub fn clear(gl: &Gl, rgba: [f32; 4]) {
    let mut old = [0.0f32; 4];
    // SAFETY: コンテキストは BeforeRendering の間はカレントであり、`old` は 4 要素。
    unsafe {
        gl.get_parameter_f32_slice(glow::COLOR_CLEAR_VALUE, &mut old);
        gl.clear_color(rgba[0], rgba[1], rgba[2], rgba[3]);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.clear_color(old[0], old[1], old[2], old[3]);
    }
}
