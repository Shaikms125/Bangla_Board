fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest::embed_manifest(embed_manifest::new_manifest("BanglaBoard.App"))
            .expect("unable to embed Windows application manifest");

        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/bk_board.ico");
        res.compile().expect("failed to embed app icon");
    }

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/bk_board.ico");
}