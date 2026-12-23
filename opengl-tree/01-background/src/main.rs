#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod gl;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // OpenGL で描画するレンダラーを明示的に選ぶ(OpenGL 以外なら、ここで失敗する)。
    slint::BackendSelector::new().require_opengl().select()?;

    let app = App::new()?;

    let mut scene: Option<gl::Gl> = None;
    app.window()
        .set_rendering_notifier(move |state, api| match state {
            slint::RenderingState::RenderingSetup => {
                eprintln!("graphics api: {api:?}");
                scene = gl::context_from_api(api);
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
