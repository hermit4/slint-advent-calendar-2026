//! OpenGL を直接扱う、このクレートで唯一のモジュール。
//!
//! クレートルートは `#![deny(unsafe_code)]` なので、`unsafe` が書けるのはここだけ
//! (`main.rs` の `mod gl;` に付けた `#[allow(unsafe_code)]` による)。
use std::rc::Rc;

use glow::HasContext;

/// 共有する GL コンテキスト。
pub type Gl = Rc<glow::Context>;

/// Slint から渡された描画 API から GL コンテキストを作る。OpenGL 以外なら `None`。
pub fn context_from_api(api: &slint::GraphicsAPI<'_>) -> Option<Gl> {
    match api {
        slint::GraphicsAPI::NativeOpenGL { get_proc_address } => {
            // SAFETY: ローダー関数は Slint がカレントのコンテキストに対して渡したもので、
            // 返すアドレスはそのコンテキストの関数。Slint は RenderingSetup から
            // RenderingTeardown までの間、そのコンテキストを有効に保つ。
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
