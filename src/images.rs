//! **Images**: PNGs in the project's `images/` folder, drawn by name
//! (`images/title.png` is the image `"title"`) with no grid and no
//! sprite index.
//!
//! Two halves, kept apart so the queries work without a window:
//!
//! - `ImageIndex` knows every image's name and native size, read from
//!   the **VFS** and the PNG header. It backs `gfx.img_size` /
//!   `gfx.has_img`, so those work in the windowless game builder too.
//! - `ImageTextures` owns the GPU textures the `gfx.img*` draw calls
//!   use. It loads every image at startup and, in **dev mode**, reloads
//!   only the images that changed.

use crate::vfs::VirtualFs;
use sola_raylib::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::SystemTime;

/// Native `(width, height)` from a PNG's header, without decoding the
/// pixels. None when `bytes` isn't a PNG.
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let info = reader.info();
    Some((info.width, info.height))
}

/// Every image's name and native size. Shared (behind `Rc<RefCell>`)
/// between the `gfx.img_size` / `gfx.has_img` closures and the session,
/// which rescans it when images change.
#[derive(Default)]
pub struct ImageIndex {
    sizes: HashMap<String, (u32, u32)>,
    /// The VFS of the last scan, kept for the dev-mode casing warning.
    vfs: Option<Rc<dyn VirtualFs>>,
    /// Missing names already checked for a casing mismatch, so a
    /// misspelled name drawn every frame only walks the folder once.
    misses_checked: RefCell<HashSet<String>>,
}

impl ImageIndex {
    /// Re-reads every image's name and size from `vfs`. Files that
    /// aren't valid PNGs are left out.
    pub fn rescan(&mut self, vfs: &Rc<dyn VirtualFs>) {
        self.sizes = vfs
            .image_names()
            .into_iter()
            .filter_map(|name| {
                let size = png_size(&vfs.read_image(&name)?)?;
                Some((name, size))
            })
            .collect();
        self.vfs = Some(vfs.clone());
        self.misses_checked.borrow_mut().clear();
    }

    /// Native size of image `name`, or None (after a dev-mode casing
    /// check) when there's no such image.
    pub fn size(&self, name: &str) -> Option<(u32, u32)> {
        let size = self.sizes.get(name).copied();
        if size.is_none() {
            self.note_miss(name);
        }
        size
    }

    /// Called when a lookup for `name` found nothing. In dev mode, warns
    /// once if an image matches `name` only when letter case is ignored.
    pub fn note_miss(&self, name: &str) {
        if !self.misses_checked.borrow_mut().insert(name.to_string()) {
            return;
        }
        if let Some(warning) = self
            .vfs
            .as_ref()
            .and_then(|v| v.take_image_case_warning(name))
        {
            crate::msg::warn!("{warning}");
        }
    }

    pub fn len(&self) -> usize {
        self.sizes.len()
    }
}

/// Decodes a PNG and uploads it as a point-filtered texture, the same
/// filtering the sprite sheet uses.
fn load_texture(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    name: &str,
    bytes: &[u8],
) -> Option<Texture2D> {
    let image = Image::load_image_from_mem(".png", bytes)
        .map_err(|e| crate::msg::err!("failed to decode images/{name}.png: {e}"))
        .ok()?;
    let texture = rl
        .load_texture_from_image(thread, &image)
        .map_err(|e| crate::msg::err!("failed to upload images/{name}.png: {e}"))
        .ok()?;
    texture.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
    Some(texture)
}

/// GPU textures for every image, by name.
pub struct ImageTextures {
    textures: HashMap<String, Texture2D>,
    manifest: HashMap<String, SystemTime>,
}

impl ImageTextures {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread, vfs: &dyn VirtualFs) -> Self {
        let textures = vfs
            .image_names()
            .into_iter()
            .filter_map(|name| {
                let texture = load_texture(rl, thread, &name, &vfs.read_image(&name)?)?;
                Some((name, texture))
            })
            .collect();
        Self {
            textures,
            manifest: vfs.image_manifest(),
        }
    }

    /// **Live reload**: reloads only images whose file was added or
    /// changed, and drops removed ones. Returns true when anything
    /// changed. Always false on a bundle, which has no mtimes.
    pub fn reload_if_changed(
        &mut self,
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
        vfs: &dyn VirtualFs,
    ) -> bool {
        let manifest = vfs.image_manifest();
        if manifest == self.manifest {
            return false;
        }
        self.textures.retain(|name, _| manifest.contains_key(name));
        for (name, mtime) in &manifest {
            if self.manifest.get(name) == Some(mtime) {
                continue;
            }
            match vfs
                .read_image(name)
                .and_then(|bytes| load_texture(rl, thread, name, &bytes))
            {
                Some(texture) => {
                    self.textures.insert(name.clone(), texture);
                }
                None => {
                    self.textures.remove(name);
                }
            }
        }
        self.manifest = manifest;
        true
    }

    /// The texture for image `name`, or None (noted on `index` for the
    /// dev-mode casing warning) when there's no such image.
    pub fn find(&self, index: &ImageIndex, name: &str) -> Option<&Texture2D> {
        let tex = self.textures.get(name);
        if tex.is_none() {
            index.note_miss(name);
        }
        tex
    }
}
