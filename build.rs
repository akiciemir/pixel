fn main() {
    println!("cargo:rerun-if-changed=assets/pixel.rc");
    println!("cargo:rerun-if-changed=assets/pixel.ico");
    embed_resource::compile("assets/pixel.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
