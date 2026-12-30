fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/pawly.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/pawly.ico")
            .set("ProductName", "Pawly")
            .set("FileDescription", "Pawly")
            .compile()
            .expect("embed Pawly icon");
    }
}
