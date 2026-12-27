fn main() {
    println!("cargo:rerun-if-changed=assets/russy.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/russy.ico")
            .set("FileDescription", "Russy")
            .set("ProductName", "Russy")
            .set("OriginalFilename", "Russy.exe")
            .compile()
            .expect("embed Russy icon in the Windows executable");
    }
}
