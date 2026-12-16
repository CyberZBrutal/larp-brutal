//! Pictures of the in-game overlay's showcase states, for looking at a change of its look without the game:
//! `LARP_UI_SNAPSHOTS=<folder> cargo test -p larp-ingame-ui --test snapshots -- --ignored` writes one PNG
//! per state (1920 x 1080, over a plain backdrop).

use larp_ingame_ui::showcase;
use larp_ui::backdrop;
use larp_ui::primitives::OutputSpec;
use larp_ui::raster::render;
use larp_ui::shade::UiParams;
use larp_ui::soft::write_png;
use larp_ui::text::{ATLAS_SIZE, TextSystem};

#[test]
#[ignore = "writes pictures; run by hand with LARP_UI_SNAPSHOTS set"]
fn write_showcase_pictures() {
    let Some(dir) = std::env::var_os("LARP_UI_SNAPSHOTS") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (w, h) = (1920, 1080);
    let spec = OutputSpec::new(w, h, 1);
    let mut text = TextSystem::new();
    let frames = showcase::frames(spec, &mut text).unwrap();
    let bg = backdrop::for_scene(false, w, h, None);
    for (name, packet) in frames {
        let image = render(&packet, &bg, text.atlas().pixels(), ATLAS_SIZE, UiParams::default());
        write_png(&image, &dir.join(name.replace("_4k", "_1080p"))).unwrap();
    }
}
