mod assetsapi_ffi;

use assetsapi_ffi::{
    add_file_resource_pack,
    set_memory_asset,
    set_block_asset,
    AssetsApiBlockMode,
};

/// Indonesia: Contoh pemakaian AssetsAPI dari Rust.
/// English  : Example of using AssetsAPI from Rust.
#[ctor::ctor]
fn main() {
    // Indonesia: Tambah rule file dari resource pack.
    // English  : Add a file rule from the resource pack.
/*
    let ok = add_file_resource_pack("gui/title.png", "gui/title.png");
    println!("add_file_resource_pack = {ok}");
*/
    // Indonesia: Tambah asset dari byte slice Rust.
    // English  : Add an asset from a Rust byte slice.
    let bytes: &[u8] = include_bytes!("assets/resources/start_screen.json");
    let ok = set_memory_asset("resource_packs/vanilla/ui/start_screen.json", bytes);
    println!("set_memory_asset = {ok}");

    // Indonesia: Blokir folder dengan mode Empty.
    // English  : Block a folder with Empty mode.

    let ok = set_block_asset(
        "resource_packs/vanilla/__brarchive/ui.brarchive",
        true,
        AssetsApiBlockMode::Empty,
    );
    println!("set_block_asset = {ok}");

    // Indonesia: Contoh kalau ingin memanggil fungsi mentah extern "C" langsung.
    // English  : Example if you want to call the raw extern "C" functions directly.
/*
    unsafe {
        assetsapi_ffi::assetsapi_clear_rules();
        assetsapi_ffi::assetsapi_reset_rules();
    }
*/
}
