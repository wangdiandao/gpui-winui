//! Embeds the project icon in the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon/gpui-winui.ico");
    // Does nothing when the target is not Windows.
    embed_resource::compile("gallery.rc", embed_resource::NONE)
        .manifest_required()
        .expect("gallery.rc compiles");
}
