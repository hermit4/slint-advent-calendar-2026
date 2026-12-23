#![deny(unsafe_code)]

mod color;
#[allow(unsafe_code)]
mod gl;
mod math;
mod tree;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // OpenGL を使用するレンダラーを要求する。
    slint::BackendSelector::new().require_opengl().select()?;

    let app = App::new()?;
    let app_weak = app.as_weak();

    // 点滅の間だけ、一定の間隔で再描画を要求する。止めている間は、再描画を要求しない。
    let timer = slint::Timer::default();
    let redraw_target = app.as_weak();
    app.on_blink_toggled(move |on| {
        if on {
            let target = redraw_target.clone();
            timer.start(
                slint::TimerMode::Repeated,
                std::time::Duration::from_millis(16),
                move || {
                    if let Some(app) = target.upgrade() {
                        app.window().request_redraw();
                    }
                },
            );
        } else {
            timer.stop();
        }
    });
    let started = std::time::Instant::now();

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
                scene = context.and_then(|gl| match gl::Scene::new(&gl, &tree::tree()) {
                    Ok(scene) => {
                        eprintln!("gl version: {}", gl::version_string(&gl));
                        eprintln!("depth bits: {}", gl::depth_bits(&gl));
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
                        yaw: app.get_yaw().to_radians(),
                        pitch: app.get_pitch().to_radians(),
                        lamp_color: color::hue_to_rgb(app.get_hue()),
                        blinking: app.get_blinking(),
                        time: started.elapsed().as_secs_f32(),
                    });
                }
            }
            slint::RenderingState::RenderingTeardown => drop(scene.take()),
            _ => {}
        })
        .map_err(|e| slint::PlatformError::Other(e.to_string()))?;

    app.run()
}
