fn main() {
    // 見た目を環境(Qt の有無)に依らず同じにするため、スタイルを固定する。
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).unwrap();
}
