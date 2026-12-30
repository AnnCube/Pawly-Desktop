fn main() {
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rerun-if-changed=assets/pawly.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/pawly.ico")
            .set("ProductName", "Pawly")
            .set("FileDescription", "Pawly")
            .compile()
            .expect("embed Pawly icon");
    }
}
