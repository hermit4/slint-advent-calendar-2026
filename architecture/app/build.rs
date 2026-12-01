fn main() {
    // デバッグビルド(cargo test を含む)だけ、テストから要素を探すためのデバッグ情報を入れる。
    // リリースビルドには入れない。
    let debug = std::env::var("PROFILE").as_deref() == Ok("debug");
    let config = slint_build::CompilerConfiguration::new()
        .with_edition((1, 19))
        .with_debug_info(debug);
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint のビルドに失敗");
}
