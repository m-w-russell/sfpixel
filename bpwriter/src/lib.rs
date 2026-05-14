use flate2::{write::ZlibEncoder, Compression};
use std::io::Write;
use wasm_bindgen::prelude::*;

const SAVE_VERSION: i32 = 60;
const BUILD_VERSION: i32 = 489_969;
const CLASS_SIGN: &str = "/Game/FactoryGame/Buildable/Factory/SignDigital/Build_StandaloneWidgetSign_Square_Small.Build_StandaloneWidgetSign_Square_Small_C";
const RECIPE_SIGN: &str = "/Game/FactoryGame/Recipes/Buildings/Recipe_StandaloneWidgetSign_Square_Small.Recipe_StandaloneWidgetSign_Square_Small_C";
const IRON_PLATE_REINFORCED: &str = "/Game/FactoryGame/Resource/Parts/IronPlateReinforced/Desc_IronPlateReinforced.Desc_IronPlateReinforced_C";
const QUARTZ_CRYSTAL: &str =
    "/Game/FactoryGame/Resource/Parts/QuartzCrystal/Desc_QuartzCrystal.Desc_QuartzCrystal_C";
const ICON_LIBRARY_PACKAGE: &str = "/Game/FactoryGame/-Shared/Blueprint/IconLibrary";
const ICON_LIBRARY_ASSET: &str = "IconLibrary";

const CHUNK_SIZE: usize = 131_072; //Max game chunk data size

// Copied from the user's current-game single-sign SBP.
// Header SaveObjectVersionData bytes: offset 376..572 in signtest.sbp.
const SAVE_OBJECT_VERSION_DATA: &[u8] = include_bytes!("../templates/save_object_version_data.bin");
// Per actor BlobData payload: the single sign's TArray<uint8> contents.
const SIGN_ACTOR_DATA: &[u8] = include_bytes!("../templates/sign_actor_data.bin");

// In SIGN_ACTOR_DATA, these are the raw FLinearColor payload starts for:
// mForegroundColor, mBackgroundColor, mAuxilaryColor.
const COLOR_OFFSETS: [usize; 3] = [1072, 1185, 1296];

#[wasm_bindgen]
pub struct Blueprint {
    width: u32,
    height: u32,
    spacing_cm: f32,
    colors: Vec<[f32; 4]>,
}

#[wasm_bindgen]
impl Blueprint {
    #[wasm_bindgen(constructor)]
    pub fn new(width: u32, height: u32) -> Blueprint {
        let count = width.saturating_mul(height) as usize;
        Blueprint {
            width,
            height,
            spacing_cm: 100.0,
            colors: vec![[0.7835378, 0.28762072, 0.057805404, 1.0]; count],
        }
    }

    pub fn set_spacing_cm(&mut self, spacing_cm: f32) {
        self.spacing_cm = spacing_cm.max(1.0);
    }

    pub fn set_color(&mut self, x: u32, y: u32, r: f32, g: f32, b: f32, a: f32) {
        if x < self.width && y < self.height {
            let i = (y * self.width + x) as usize;
            self.colors[i] = [r, g, b, a];
        }
    }

    pub fn export_sbp(&self) -> Vec<u8> {
        write_sbp(self.width, self.height, self.spacing_cm, &self.colors)
    }

    pub fn export_sbpcfg(&self, description: &str) -> Vec<u8> {
        write_sbpcfg(description)
    }
}

fn write_sbp(width: u32, height: u32, spacing: f32, colors: &[[f32; 4]]) -> Vec<u8> {
    let count = width.saturating_mul(height) as usize;
    let mut out = Vec::new();

    w_i32(&mut out, 2); // HeaderVersion
    w_i32(&mut out, SAVE_VERSION);
    w_i32(&mut out, BUILD_VERSION);
    w_i32(&mut out, width as i32); // Dimensions.X
    w_i32(&mut out, height as i32); // Dimensions.Y
    w_i32(&mut out, 4); // Dimensions.Z, enough for a small sign

    // Costs copied from the single-sign blueprint, multiplied by sign count.
    w_i32(&mut out, 2);
    w_obj_ref(&mut out, "", IRON_PLATE_REINFORCED);
    w_i32(&mut out, count as i32);
    w_obj_ref(&mut out, "", QUARTZ_CRYSTAL);
    w_i32(&mut out, (count * 5) as i32);

    w_i32(&mut out, 1);
    w_obj_ref(&mut out, "", RECIPE_SIGN);

    out.extend_from_slice(SAVE_OBJECT_VERSION_DATA);

    let mut toc = Vec::new();
    w_i32(&mut toc, count as i32);

    let mut blob = Vec::new();
    w_i32(&mut blob, count as i32);

    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            let instance = format!(
                "Persistent_Level:PersistentLevel.Build_StandaloneWidgetSign_Square_Small_C_{}",
                2_147_453_874u32.saturating_sub(idx as u32)
            );

            // Blueprint TOCData actor entry.
            w_bool32(&mut toc, true); // isActor
            w_fstring(&mut toc, CLASS_SIGN); // ClassName
            w_obj_ref(&mut toc, "Persistent_Level", &instance);
            w_u32(&mut toc, 8); // ObjectFlags, copied from sample
            w_bool32(&mut toc, true); // NeedTransform
            let tx = x as f32 * spacing;
            let ty = 0.0;
            let tz = (height - 1 - y) as f32 * spacing;

            w_transform3f(&mut toc, tx, ty, tz);
            w_bool32(&mut toc, false); // WasPlacedInLevel

            // Blueprint BlobData object entry.
            let mut data = SIGN_ACTOR_DATA.to_vec();
            patch_sign_colors(
                &mut data,
                colors.get(idx).copied().unwrap_or([1.0, 1.0, 1.0, 1.0]),
            );
            w_i32(&mut blob, data.len() as i32);
            blob.extend_from_slice(&data);
        }
    }

    let mut binary = Vec::new();
    let total_size = 4 + toc.len() + 4 + blob.len();
    w_i32(&mut binary, total_size as i32);
    w_i32(&mut binary, toc.len() as i32);
    binary.extend_from_slice(&toc);
    w_i32(&mut binary, blob.len() as i32);
    binary.extend_from_slice(&blob);

    out.extend_from_slice(&compressed_chunks(&binary));
    out
}

fn write_sbpcfg(description: &str) -> Vec<u8> {
    let mut out = Vec::new();
    w_i32(&mut out, 6); // ConfigVersion
    w_fstring(&mut out, description);
    w_i32(&mut out, 5); // IconID.IconID; arbitrary, same as sample
    w_f32(&mut out, 0.107023954);
    w_f32(&mut out, 0.43415496);
    w_f32(&mut out, 0.558341);
    w_f32(&mut out, 1.0);
    w_fstring(&mut out, ICON_LIBRARY_PACKAGE);
    w_fstring(&mut out, ICON_LIBRARY_ASSET);
    // FPlayerInfoHandle for SaveVersion >= 57: ServiceProvider uint8 + PlayerInfoTableIndex int32
    out.push(0);
    w_i32(&mut out, 0);
    out
}

fn patch_sign_colors(data: &mut [u8], rgba: [f32; 4]) {
    for &off in &COLOR_OFFSETS {
        for (i, v) in rgba.iter().enumerate() {
            data[off + i * 4..off + i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
}

fn compressed_chunks(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();

    for chunk in raw.chunks(CHUNK_SIZE) {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(chunk).unwrap();
        let compressed = enc.finish().unwrap();

        w_u32(&mut out, 0x9E2A83C1); // PACKAGE_FILE_TAG
        w_u32(&mut out, 0x22222222); // UE5 chunk header
        w_i64(&mut out, CHUNK_SIZE as i64);
        out.push(3); // zlib

        w_i64(&mut out, compressed.len() as i64);
        w_i64(&mut out, chunk.len() as i64);

        w_i64(&mut out, compressed.len() as i64);
        w_i64(&mut out, chunk.len() as i64);

        out.extend_from_slice(&compressed);
    }

    out
}

fn w_transform3f(out: &mut Vec<u8>, x: f32, y: f32, z: f32) {
    // FTransform3f: quat x,y,z,w; translation x,y,z; scale x,y,z
    for v in [0.0, 0.0, 0.0, 1.0, x, y, z, 1.0, 1.0, 1.0] {
        w_f32(out, v);
    }
}

fn w_obj_ref(out: &mut Vec<u8>, level: &str, path: &str) {
    w_fstring(out, level);
    w_fstring(out, path);
}

fn w_fstring(out: &mut Vec<u8>, s: &str) {
    if s.is_empty() {
        w_i32(out, 0);
    } else {
        w_i32(out, s.len() as i32 + 1);
        out.extend_from_slice(s.as_bytes());
        out.push(0);
    }
}
fn w_bool32(out: &mut Vec<u8>, v: bool) {
    w_u32(out, if v { 1 } else { 0 });
}
fn w_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn w_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn w_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn w_i64(out: &mut Vec<u8>, v: i64) {
    out.extend_from_slice(&v.to_le_bytes());
}
