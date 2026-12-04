fn main() {
    let icon = "../src-tauri/icons/icon.ico";
    println!("cargo:rerun-if-changed={icon}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon(icon)
            .set("ProductName", "synapse4-editor")
            .set("FileDescription", "synapse4-editor")
            .compile()
            .expect("embed Windows application icon");
    }
}
