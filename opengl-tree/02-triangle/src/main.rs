#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod gl;
mod tree;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // OpenGL で描画するレンダラーを明示的に選ぶ(OpenGL 以外なら、ここで失敗する)。
    slint::BackendSelector::new().require_opengl().select()?;

    let app = App::new()?;
    let app_weak = app.as_weak();

    let mut scene: Option<gl::Scene> = None;
    app.window()
        .set_rendering_notifier(move |state, api| match state {
            slint::RenderingState::RenderingSetup => {
                eprintln!("graphics api: {api:?}");
                scene = gl::context_from_api(api).and_then(|gl| {
                    match gl::Scene::new(&gl, &tree::triangle()) {
                        Ok(scene) => {
                            eprintln!("gl version: {}", gl::version_string(&gl));
                            Some(scene)
                        }
                        Err(err) => {
                            eprintln!("cannot create the scene: {err}");
                            None
                        }
                    }
                });
            }
            slint::RenderingState::BeforeRendering => {
                if let (Some(scene), Some(app)) = (&scene, app_weak.upgrade()) {
                    let size = app.window().size();
                    scene.draw(&gl::SceneParams {
                        aspect: size.width as f32 / size.height.max(1) as f32,
                    });
                }
            }
            slint::RenderingState::RenderingTeardown => drop(scene.take()),
            _ => {}
        })
        .map_err(|e| slint::PlatformError::Other(e.to_string()))?;

    app.run()
}
