fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/dialog.rc");
        println!("cargo:rerun-if-changed=assets/icon.ico");
        embed_resource::compile("assets/dialog.rc", embed_resource::NONE);
    }
}
