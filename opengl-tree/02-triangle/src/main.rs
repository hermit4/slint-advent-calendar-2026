#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod gl;
mod tree;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // OpenGL を使用するレンダラーを要求する。
    slint::BackendSelector::new().require_opengl().select()?;

    let app = App::new()?;
    let app_weak = app.as_weak();

    let mut scene: Option<gl::Scene> = None;
    app.window()
        .set_rendering_notifier(move |state, api| match state {
            slint::RenderingState::RenderingSetup => {
                eprintln!("graphics api: {api:?}");
                // SAFETY: `api` は、この描画コールバックが、いま渡してきたもの。
                // 作った値は、このクロージャの `scene` にだけ持つ。使うのは `BeforeRendering`、
                // 破棄するのは `RenderingTeardown` で、どちらも Slint のコンテキストがカレントのコールバックの中。
                #[allow(unsafe_code)]
                let context = unsafe { gl::context_from_api(api) };
                scene = context.and_then(|gl| match gl::Scene::new(&gl, &tree::triangle()) {
                    Ok(scene) => {
                        eprintln!("gl version: {}", gl::version_string(&gl));
                        Some(scene)
                    }
                    Err(err) => {
                        eprintln!("cannot create the scene: {err}");
                        None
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
