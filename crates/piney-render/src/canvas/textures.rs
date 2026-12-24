//! The textures a frame's commands name, on the GPU: a file's through a
//! palette and the EE's own uploads, kept from frame to frame, and the
//! frame buffer's copies.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use wgpu::util::DeviceExt;

use super::pixel::TARGET_FORMAT;
use crate::{Assets, Filter, Gpu, Upload, Wrap};

/// What a texture is known by: a file's texture through a palette, or a
/// run-time upload by its contents (the same line of text uploaded every
/// frame is one texture); or the frame buffer: this frame's `n`-th copy of
/// it ([`crate::TexRef::FrameBuffer`]), or the last frame's picture.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TexKey {
    Ccs { file: String, texture: u32, clut: u32 },
    Upload(u64),
    Copy(usize),
    Previous,
}

struct GpuTex {
    texture: wgpu::Texture,
    /// One bind group per sampler (see [`sampler_index`]).
    groups: Vec<wgpu::BindGroup>,
    /// The last frame a run-time upload was in.
    last_used: u64,
    uses: u8,
}

impl GpuTex {
    fn size(&self) -> (u32, u32) {
        (self.texture.width(), self.texture.height())
    }

    fn texels(&self) -> u64 {
        u64::from(self.texture.width()) * u64::from(self.texture.height())
    }
}

/// Run-time uploads of at least this many texels (a movie's picture, a new
/// one every frame) go as soon as a frame does not upload them.
const BIG_UPLOAD: u64 = 256 * 256;
/// Smaller uploads (lines of text, a cursor's icon) are kept this many
/// frames after their last use, for when they come back.
const UPLOAD_KEEP: u64 = 300;

/// One canvas draw. Bytes count RGBA8 texels, not allocator overhead.
#[derive(Clone, Copy, Default)]
pub struct UploadStats {
    pub hits: u32,
    pub restored: u32,
    pub restored_bytes: u64,
    pub created: u32,
    pub created_bytes: u64,
    pub files_created: u32,
    pub file_bytes: u64,
    pub expired: u32,
    pub bypassed: u32,
    pub evicted: u32,
    pub budget: u64,
    pub charged: u64,
    pub payload: u64,
    pub entries: usize,
    pub upload_us: u64,
    pub file_us: u64,
}

// A second tier only for textures the original policy would release.
// Keep its index separate: take_uploads mustn't scan this every frame.
// A minimum charge bounds even tiny textures and their four bind groups.
const MIN_CHARGE: u64 = 64 * 1024;
struct Reserve<T> {
    limit: u64,
    charged: u64,
    payload: u64,
    held: HashMap<u64, (u64, u64, T)>,
    order: BTreeSet<(u64, u64)>,
}

impl<T> Reserve<T> {
    fn new(limit: u64) -> Self {
        Self { limit, charged: 0, payload: 0, held: HashMap::new(), order: BTreeSet::new() }
    }

    fn take(&mut self, key: u64) -> Option<T> {
        let (age, bytes, item) = self.held.remove(&key)?;
        self.order.remove(&(age, key));
        self.charged -= bytes.max(MIN_CHARGE);
        self.payload -= bytes;
        Some(item)
    }

    fn park(&mut self, key: u64, last: u64, bytes: u64, item: T, stats: &mut UploadStats) {
        let charge = bytes.max(MIN_CHARGE);
        if charge > self.limit {
            stats.bypassed += 1;
            return;
        }
        self.take(key);
        self.held.insert(key, (last, bytes, item));
        self.order.insert((last, key));
        self.charged += charge;
        self.payload += bytes;
        while self.charged > self.limit {
            let &(_, oldest) = self.order.first().expect("charged entry");
            self.take(oldest);
            stats.evicted += 1;
        }
    }
}

fn reusable(texels: u64, uses: u8) -> bool {
    // Large one-off pictures (notably movies) still expire immediately.
    texels < BIG_UPLOAD || uses >= 8
}

/// A sampler's place among the four ([`Textures::group`]).
pub fn sampler_index(filter: Filter, wrap: Wrap) -> usize {
    (filter == Filter::Linear) as usize * 2 + (wrap == Wrap::Clamp) as usize
}

pub struct Textures {
    layout: wgpu::BindGroupLayout,
    samplers: Vec<wgpu::Sampler>,
    held: HashMap<TexKey, GpuTex>,
    missing: HashSet<TexKey>,
    white: GpuTex,
    /// This frame's copies of the frame buffer, by [`TexKey::Copy`] index.
    copies: Vec<GpuTex>,
    /// The last frame's picture ([`TexKey::Previous`]), target-sized.
    previous: Option<GpuTex>,
    /// Frames drawn, for the uploads' ages.
    frame_no: u64,
    reserve: Reserve<GpuTex>,
    stats: UploadStats,
    tracing: bool,
}

impl Textures {
    pub(super) fn new(gpu: &Gpu) -> Textures {
        let layout = texture_layout(&gpu.device);
        let samplers = [
            (Filter::Nearest, Wrap::Repeat),
            (Filter::Nearest, Wrap::Clamp),
            (Filter::Linear, Wrap::Repeat),
            (Filter::Linear, Wrap::Clamp),
        ]
        .map(|(f, w)| {
            let filter = if f == Filter::Linear { wgpu::FilterMode::Linear } else { wgpu::FilterMode::Nearest };
            let mode = if w == Wrap::Clamp { wgpu::AddressMode::ClampToEdge } else { wgpu::AddressMode::Repeat };
            gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: None,
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: filter,
                min_filter: filter,
                ..Default::default()
            })
        })
        .to_vec();
        let white = filled(gpu, &layout, &samplers, (1, 1), &[255; 4]);
        Textures {
            layout,
            samplers,
            held: HashMap::new(),
            missing: HashSet::new(),
            white,
            copies: Vec::new(),
            previous: None,
            frame_no: 0,
            reserve: Reserve::new(
                std::env::var("PINEY_DECK_CACHE_MIB").ok().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0).min(1024)
                    << 20,
            ),
            stats: UploadStats::default(),
            tracing: std::env::var_os("PINEY_REDRAW_CSV").is_some(),
        }
    }

    /// The texture's bind group: its view, then its sampler.
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// A new frame's run-time textures, by the ids its commands name them
    /// with. Those it did not upload go: big ones at once, the rest once
    /// unused for [`UPLOAD_KEEP`] frames.
    pub(super) fn take_uploads(&mut self, gpu: &Gpu, uploads: &[Upload]) -> HashMap<u32, TexKey> {
        let start = self.tracing.then(std::time::Instant::now);
        self.stats = UploadStats::default();
        let stats = &mut self.stats;
        self.frame_no += 1;
        let now = self.frame_no;
        let mut named = HashMap::new();
        for u in uploads {
            let mut hasher = DefaultHasher::new();
            u.hash(&mut hasher);
            let id = hasher.finish();
            let key = TexKey::Upload(id);
            let held = match self.held.entry(key.clone()) {
                std::collections::hash_map::Entry::Occupied(e) => {
                    stats.hits += 1;
                    e.into_mut()
                }
                std::collections::hash_map::Entry::Vacant(e) => {
                    if let Some(t) = self.reserve.take(id) {
                        stats.restored += 1;
                        stats.restored_bytes += t.texels() * 4;
                        e.insert(t)
                    } else {
                        let img = crate::assets::upload_image(u);
                        stats.created += 1;
                        stats.created_bytes += img.rgba.len() as u64;
                        e.insert(filled(gpu, &self.layout, &self.samplers, (img.width, img.height), &img.rgba))
                    }
                }
            };
            if held.last_used != now {
                held.uses = held.uses.saturating_add(1);
            }
            held.last_used = now;
            named.insert(u.id, key);
        }
        for (key, t) in self.held.extract_if(|k, t| {
            matches!(k, TexKey::Upload(_))
                && t.last_used != now
                && (t.texels() >= BIG_UPLOAD || now - t.last_used >= UPLOAD_KEEP)
        }) {
            stats.expired += 1;
            if let TexKey::Upload(id) = key
                && reusable(t.texels(), t.uses)
            {
                self.reserve.park(id, t.last_used, t.texels() * 4, t, stats);
            } else {
                stats.bypassed += 1;
            }
        }
        stats.budget = self.reserve.limit;
        stats.charged = self.reserve.charged;
        stats.payload = self.reserve.payload;
        stats.entries = self.reserve.held.len();
        if let Some(at) = start {
            stats.upload_us = at.elapsed().as_micros() as u64;
        }
        named
    }

    pub fn upload_stats(&self) -> UploadStats {
        self.stats
    }

    /// Active textures and copies plus the reserve. Excludes render targets.
    pub fn resident_bytes(&self) -> u64 {
        self.bytes()
    }

    /// A kept texture's size, a file's uploaded on first use; None where
    /// the file has no such texture.
    pub(super) fn size(&mut self, gpu: &Gpu, assets: &mut Assets, key: &TexKey) -> Option<(u32, u32)> {
        if let Some(t) = self.held.get(key) {
            return Some(t.size());
        }
        if self.missing.contains(key) {
            return None;
        }
        let TexKey::Ccs { file, texture, clut } = key else { return None };
        let start = self.tracing.then(std::time::Instant::now);
        let Some(img) = assets.image(file, *texture, *clut) else {
            tracing::warn!("gs: no texture {texture} / clut {clut} in {file}");
            self.missing.insert(key.clone());
            return None;
        };
        let t = filled(gpu, &self.layout, &self.samplers, (img.width, img.height), &img.rgba);
        self.stats.files_created += 1;
        self.stats.file_bytes += t.texels() * 4;
        if let Some(at) = start {
            self.stats.file_us += at.elapsed().as_micros() as u64;
        }
        let size = t.size();
        self.held.insert(key.clone(), t);
        Some(size)
    }

    /// What a draw binds: the texture through sampler `sampler`
    /// ([`sampler_index`]), or white for none.
    pub(super) fn group(&self, key: Option<&TexKey>, sampler: usize) -> &wgpu::BindGroup {
        let tex = key.and_then(|key| match key {
            TexKey::Copy(n) => self.copies.get(*n),
            TexKey::Previous => self.previous.as_ref(),
            _ => self.held.get(key),
        });
        &tex.unwrap_or(&self.white).groups[sampler]
    }

    /// Room for this frame's copies of the frame buffer. The last frame's
    /// serve again where the size is the same: the copy fills them, or
    /// (`fills` false, part of it past the frame buffer) what it leaves must
    /// be zeros, so those are made anew.
    pub(super) fn make_copies(&mut self, gpu: &Gpu, copies: impl Iterator<Item = ((u32, u32), bool)>) {
        let mut last = std::mem::take(&mut self.copies).into_iter();
        let again = |(size, fills): ((u32, u32), bool)| {
            let kept = last.next().filter(|t| fills && t.size() == size);
            kept.unwrap_or_else(|| copy_texture(gpu, &self.layout, &self.samplers, size))
        };
        self.copies = copies.map(again).collect();
    }

    pub(super) fn copy(&self, n: usize) -> &wgpu::Texture {
        &self.copies[n].texture
    }

    /// Where the last frame's picture goes, of the frame buffer's size.
    pub(super) fn previous(&mut self, gpu: &Gpu, size: (u32, u32)) -> &wgpu::Texture {
        let kept = self.previous.take().filter(|p| p.size() == size);
        let kept = kept.unwrap_or_else(|| copy_texture(gpu, &self.layout, &self.samplers, size));
        &self.previous.insert(kept).texture
    }

    /// Drop what came from the files, another disc's or stream's being read
    /// from here on.
    pub(super) fn forget_files(&mut self) {
        self.held.retain(|k, _| matches!(k, TexKey::Upload(_)));
        self.reserve = Reserve::new(self.reserve.limit);
        self.missing.clear();
    }

    /// How many files' textures are kept, and how many run-time ones.
    pub fn held(&self) -> (usize, usize) {
        let uploads = self.held.keys().filter(|k| matches!(k, TexKey::Upload(_))).count();
        (self.held.len() - uploads, uploads + self.reserve.held.len())
    }

    /// Everything's bytes, the copies with it.
    pub(super) fn bytes(&self) -> u64 {
        self.reserve.payload
            + 4 * self.held.values().chain(&self.copies).chain(&self.previous).map(GpuTex::texels).sum::<u64>()
    }
}

fn texture_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("texture"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

/// A texture of `rgba`.
fn filled(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    samplers: &[wgpu::Sampler],
    (width, height): (u32, u32),
    rgba: &[u8],
) -> GpuTex {
    let texture = gpu.device.create_texture_with_data(
        &gpu.queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // The art's own values: the GS does not linearise texels.
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        rgba,
    );
    bound(&gpu.device, layout, samplers, texture)
}

/// An empty texture of the frame buffer's format that the target can be
/// copied into and drawn from; it starts as zeros.
fn copy_texture(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    samplers: &[wgpu::Sampler],
    (width, height): (u32, u32),
) -> GpuTex {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("frame buffer copy"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TARGET_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    bound(&gpu.device, layout, samplers, texture)
}

/// `texture` with a bind group per sampler.
fn bound(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    samplers: &[wgpu::Sampler],
    texture: wgpu::Texture,
) -> GpuTex {
    let view = texture.create_view(&Default::default());
    let groups = samplers
        .iter()
        .map(|s| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(s) },
                ],
            })
        })
        .collect();
    GpuTex { texture, groups, last_used: 0, uses: 0 }
}

#[cfg(test)]
mod reserve_tests {
    use super::*;
    #[test]
    #[ignore = "requires a headless adapter"]
    fn restore_real_upload_after_expiry() {
        let gpu = Gpu::headless().unwrap();
        let img = Upload {
            id: 1,
            width: 2,
            height: 2,
            format: crate::UploadFormat::Psmct32,
            pixels: vec![77; 16],
            clut: None,
        };
        for limit in [0, 1 << 30] {
            let mut tex = Textures::new(&gpu);
            tex.reserve = Reserve::new(limit);
            tex.take_uploads(&gpu, std::slice::from_ref(&img));
            assert_eq!(tex.stats.created, 1);
            for _ in 0..UPLOAD_KEEP {
                tex.take_uploads(&gpu, &[]);
            }
            assert_eq!(tex.stats.expired, 1);
            assert_eq!(tex.stats.payload, if limit > 0 { 16 } else { 0 });
            tex.take_uploads(&gpu, std::slice::from_ref(&img));
            assert_eq!(tex.stats.restored, u32::from(limit > 0));
            assert_eq!(tex.stats.created, u32::from(limit == 0));
            let mut other = img.clone();
            other.pixels[0] += 1;
            tex.take_uploads(&gpu, &[other]);
            assert_eq!(tex.stats.created, 1);
            for _ in 0..UPLOAD_KEEP {
                tex.take_uploads(&gpu, &[]);
            }
            assert_eq!(tex.reserve.payload, if limit > 0 { 32 } else { 0 });
            tex.forget_files();
            assert_eq!(tex.reserve.charged, 0);
            tex.take_uploads(&gpu, std::slice::from_ref(&img));
            assert_eq!(tex.stats.created, 1);
        }
    }

    #[test]
    fn budget_and_promotion() {
        let mut r = Reserve::new(2 * MIN_CHARGE);
        let mut s = UploadStats::default();
        r.park(1, 20, 4, "one", &mut s);
        r.park(2, 11, 8, "two", &mut s);
        r.park(3, 12, 32, "three", &mut s);
        assert_eq!(s.evicted, 1);
        assert_eq!(r.take(2), None);
        assert_eq!(r.payload, 36);
        assert_eq!(r.take(1), Some("one"));
        assert_eq!(r.charged, MIN_CHARGE);
        r.park(1, 30, MIN_CHARGE + 1, "new", &mut s);
        assert_eq!(r.take(3), None);
        assert_eq!(r.take(1), Some("new"));
        assert_eq!((r.charged, r.payload, r.order.len()), (0, 0, 0));
    }
    #[test]
    fn zero_oversize_and_movies() {
        let mut s = UploadStats::default();
        for n in [0, MIN_CHARGE] {
            let mut r = Reserve::new(n);
            r.park(1, 1, n + 1, (), &mut s);
            assert!(r.held.is_empty());
        }
        assert_eq!(s.bypassed, 2);
        assert!(!reusable(BIG_UPLOAD, 1));
        assert!(reusable(BIG_UPLOAD - 1, 1));
        assert!(reusable(BIG_UPLOAD, 8));
    }
}
