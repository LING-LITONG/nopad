fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/nopad.rc");
        println!("cargo:rerun-if-changed=LICENSE");
        println!("cargo:rerun-if-changed=assets/nopad.ico");
        embed_resource::compile(
            "assets/nopad.rc",
            embed_resource::ParamsIncludeDirs(["assets"]),
        )
        .manifest_required()
        .expect("failed to embed the Nopad application icon");
    }
}
