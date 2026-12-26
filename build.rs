fn main() {
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("icons/icon.ico")
        .set("ProductName", "Eden Mod Manager")
        .compile()
        .expect("ícone do executável");
}
