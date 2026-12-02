fn main() {
    // slint-project.json のあるディレクトリを渡す。main・edition・パスの設定は
    // プロジェクトファイルから読まれ、変更があれば Cargo が再ビルドする。
    slint_build::compile(".").expect("Slint のビルドに失敗");
}
