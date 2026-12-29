//! Live scene correction, before frame generation, frame warp and separate UI planes.
//! The same pass grades the scene for RenoDX HDR ([`Filter::grade`], `crate::planes`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R10G10B10A2_UNORM};

use crate::dlss::nr;
use crate::host::{Host, HostList, transition};
use crate::planes::Layer;
use crate::resource::HostTexture;

static REDUCTION: AtomicU8 = AtomicU8::new(0);
static UNAVAILABLE: AtomicBool = AtomicBool::new(false);

pub fn ask(value: Option<f64>) {
    let percent = value.unwrap_or(0.0).clamp(0.0, 100.0).round() as u8;
    REDUCTION.store(percent, Ordering::Relaxed);
}

pub fn reduction_percent() -> u8 {
    REDUCTION.load(Ordering::Relaxed)
}

pub fn status() -> String {
    if reduction_percent() != 0 && UNAVAILABLE.load(Ordering::Relaxed) {
        "Colour filter unavailable for this picture.".into()
    } else {
        String::new()
    }
}

fn unavailable(reason: impl std::fmt::Display) {
    if !UNAVAILABLE.swap(true, Ordering::Relaxed) {
        tracing::warn!(%reason, "colour filter: showing the unmodified picture");
    }
}

/// What a [`Filter`] draws, for what it says when it cannot.
#[derive(Clone, Copy)]
enum Use {
    /// The colour filter (`color_filter`).
    Colour,
    /// RenoDX HDR's grading of the presented picture.
    Grade,
}

impl Use {
    fn fail(self, reason: impl std::fmt::Display) {
        match self {
            Self::Colour => unavailable(reason),
            Self::Grade => crate::planes::not_graded(format_args!("{reason}")),
        }
    }

    fn drawn(self) {
        match self {
            Self::Colour => UNAVAILABLE.store(false, Ordering::Relaxed),
            Self::Grade => crate::planes::graded_at_present(),
        }
    }
}

/// Owned by the presenter. Each list keeps both pictures until its fence passes.
#[derive(Default)]
pub(crate) struct Filter {
    output: Option<Arc<HostTexture>>,
    fence: Option<ID3D12Fence>,
    sent: u64,
    lists: Vec<(HostList, u64)>,
}

impl Filter {
    pub(crate) fn resize(&mut self) {
        self.output = None;
    }

    pub(crate) fn present(
        &mut self,
        host: &Host,
        scene: &HostTexture,
        size: [u32; 2],
        format: DXGI_FORMAT,
    ) -> Option<Arc<HostTexture>> {
        let percent = reduction_percent();
        let layer = (percent != 0).then(|| Layer::Corrected(f32::from(percent) / 100.0));
        self.run(host, scene, size, format, layer, Use::Colour)
    }

    /// RenoDX HDR: the presented picture graded, where the title laid no
    /// interface over it itself (`crate::planes::grade_at_present`). `None`
    /// with HDR off or HDR10: then nothing is made or drawn.
    pub(crate) fn grade(
        &mut self,
        host: &Host,
        scene: &HostTexture,
        size: [u32; 2],
        format: DXGI_FORMAT,
    ) -> Option<Arc<HostTexture>> {
        let layer = (crate::planes::grade_at_present() && format == DXGI_FORMAT_R10G10B10A2_UNORM)
            .then(|| crate::planes::grading(false));
        self.run(host, scene, size, format, layer, Use::Grade)
    }

    fn run(
        &mut self,
        host: &Host,
        scene: &HostTexture,
        size: [u32; 2],
        format: DXGI_FORMAT,
        layer: Option<Layer>,
        what: Use,
    ) -> Option<Arc<HostTexture>> {
        if self.fence.is_none() {
            if layer.is_none() {
                return None;
            }
            // SAFETY: a fence for our own lists on the graphics queue.
            match unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) } {
                Ok(fence) => self.fence = Some(fence),
                Err(error) => {
                    what.fail(error);
                    return None;
                }
            }
        }
        let fence = self.fence.as_ref()?;
        // SAFETY: our fence, signalled only after each draw.
        let finished = unsafe { fence.GetCompletedValue() };
        if finished == u64::MAX {
            crate::host::fail(format_args!(
                "colour filter: device removed while checking the submission fence"
            ));
        }
        let Some(layer) = layer else {
            if finished >= self.sent {
                *self = Self::default();
            }
            return None;
        };
        // Release every completed recording, even when a shallower queue
        // means some slots will never be chosen again after a resize.
        for (work, sent) in &mut self.lists {
            if *sent != 0 && *sent <= finished {
                work.release();
                *sent = 0;
            }
        }
        // SAFETY: the scene belongs to this present. Reject invalid inputs
        // before allocating a command list or creating any resource views.
        let desc = unsafe { scene.texture.GetDesc() };
        let Some(kind) = nr::picture(desc.Format, crate::hdr::hdr_active())
            .filter(|p| nr::valid_surface(&desc, size, format, *p))
        else {
            self.output = None;
            what.fail("unsupported scene format or dimensions");
            return None;
        };
        let index = match self.lists.iter().position(|(_, sent)| *sent == 0) {
            Some(index) => index,
            None => match host.new_closed_list_for(false) {
                Ok(work) => {
                    self.lists.push((work, 0));
                    self.lists.len() - 1
                }
                Err(error) => {
                    what.fail(error);
                    return None;
                }
            },
        };
        let (work, sent) = &mut self.lists[index];
        let target = record(
            host,
            work,
            scene,
            size,
            format,
            kind.view,
            &mut self.output,
            layer,
            what,
        )?;
        // Like NR, read after the title's compute work and before it reuses the picture.
        if let Err(error) = host.run_own_over_picture(&work.list, fence, self.sent + 1) {
            crate::host::fail(format_args!(
                "colour filter: a submitted list could not be tracked ({error})"
            ));
        }
        self.sent += 1;
        *sent = self.sent;
        what.drawn();
        Some(target)
    }
}

fn record(
    host: &Host,
    work: &HostList,
    scene: &HostTexture,
    size: [u32; 2],
    format: DXGI_FORMAT,
    view: DXGI_FORMAT,
    output: &mut Option<Arc<HostTexture>>,
    layer: Layer,
    what: Use,
) -> Option<Arc<HostTexture>> {
    if output.is_none() {
        let target = match nr::texture(
            host,
            size,
            format,
            D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
            D3D12_RESOURCE_STATE_COMMON,
        ) {
            Ok(target) => target,
            Err(error) => {
                what.fail(error);
                return None;
            }
        };
        *output = Some(Arc::new(HostTexture::own(
            target,
            D3D12_RESOURCE_STATE_COMMON.0 as u32,
        )));
    }
    let target = output.as_ref()?;
    let list = &work.list;
    let (read, unread) = crate::barriers::bracket(scene, crate::barriers::ACCESS_SHADER_RESOURCE);
    let common = D3D12_RESOURCE_STATE_COMMON;
    let render = D3D12_RESOURCE_STATE_RENDER_TARGET;
    if work.released() {
        work.open();
    } else {
        work.reset();
    }
    work.note_gpu_work();
    crate::barriers::record_textures(list, &read);
    // SAFETY: our private render target rests in COMMON between uses. The
    // presenter submits all its readers before the next draw on this queue.
    unsafe { list.ResourceBarrier(&[transition(&target.texture, common, render)]) };
    let drawn = crate::planes::record(
        host,
        list,
        &target.texture,
        size,
        format,
        &scene.texture,
        view,
        layer,
    );
    // SAFETY: the list is still open and the pass leaves the target in RENDER_TARGET.
    unsafe { list.ResourceBarrier(&[transition(&target.texture, render, common)]) };
    crate::barriers::record_textures(list, &unread);
    work.close();
    if !drawn {
        what.fail("scene draw could not be recorded");
        return None;
    }
    work.hold(Box::new((
        nr::Held(Some(scene.texture.clone())),
        target.clone(),
    )));
    Some(target.clone())
}
