#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod gl;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // OpenGL を使用するレンダラーを要求する。
    slint::BackendSelector::new().require_opengl().select()?;

    let app = App::new()?;

    let mut scene: Option<gl::Gl> = None;
    app.window()
        .set_rendering_notifier(move |state, api| match state {
            slint::RenderingState::RenderingSetup => {
                eprintln!("graphics api: {api:?}");
                // SAFETY: `api` は、この描画コールバックが、いま渡してきたもの。
                // 作った値は、このクロージャの `scene` にだけ持つ。使うのは `BeforeRendering`、
                // 破棄するのは `RenderingTeardown` で、どちらも Slint のコンテキストがカレントのコールバックの中。
                #[allow(unsafe_code)]
                let context = unsafe { gl::context_from_api(api) };
                scene = context;
            }
            slint::RenderingState::BeforeRendering => {
                if let Some(gl) = &scene {
                    gl::clear(gl, [0.10, 0.25, 0.45, 1.0]);
                }
            }
            slint::RenderingState::RenderingTeardown => drop(scene.take()),
            _ => {}
        })
        .map_err(|e| slint::PlatformError::Other(e.to_string()))?;

    app.run()
}
