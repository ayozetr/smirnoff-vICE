//! The display planes of a present, drawn into the window's back buffer.
//!
//! The title hands the display one or two planes with each present
//! (`frame_end`): its back buffer, and, where its video settings ask for a
//! user interface of its own size (its Series S preset does), a second
//! back buffer that its HUD phase draws the whole interface into: start
//! screen, menus, map, HUD (`pass_rphase_hud_postfx_q`; with one plane it
//! draws the interface into a target of its own and lays that over its
//! back buffer itself). Each plane covers the whole screen (the placement
//! it passes is the constant 0, 0, 1, 1) whatever its size, and the
//! console's display lays them over each other.
//!
//! The window's back buffer has the first plane's resolution. Later planes
//! are sampled over the full buffer and blended in the order the title
//! gives them, so a 4K interface scales to a 1080p scene. The interface is
//! premultiplied by its alpha when drawn into its cleared target, so the
//! composition uses blend factors one and one minus source alpha.
//!
//! Not read in the title: the blend its own one-plane path uses for the
//! same picture, and the order under an HDR output mode, where `frame_end`
//! gives the interface first (the layer reports no such mode).
//!
//! RenoDX HDR (`crate::hdr::is_renodx`) grades the scene before any
//! interface is over it, with a curve after RenoDX's RenoDRT (RenoDX by
//! clshortfuse, MIT; `third-party/renodx/LICENSE`): in the title's own list,
//! ahead of its HDR10 interface composite, where it presents one plane
//! ([`grade_scene`]), and at the present where the interface is a plane of
//! its own ([`grade_at_present`], drawn by `crate::color_filter::Filter::grade`).
//! Ported from Tequila v0.8.2 (c89c15e3), GPL-3.0-or-later. With HDR off or
//! HDR10 nothing of it runs.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const SOURCE: &str = concat!(include_str!("transfer.hlsl"), r#"
Texture2D<float4> plane : register(t0);
SamplerState stretch : register(s0);
cbuffer Params : register(b0) {
    float paper_white_nits;
    uint flags;
    float reduction;
    float peak_nits; // `graded` alone
};
struct Corner {
    float4 at : SV_Position;
    float2 uv : TEXCOORD0;
};
Corner corner(uint i : SV_VertexID) {
    Corner c;
    c.uv = float2(float(i & 1), float(i >> 1)) * 2.0;
    c.at = float4(c.uv.x * 2.0 - 1.0, 1.0 - c.uv.y * 2.0, 0.0, 1.0);
    return c;
}
float4 correct_scene(Corner c) : SV_Target {
    float4 col = plane.Sample(stretch, c.uv);
    if (reduction > 0.0) {
        bool hdr = (flags & 1u) != 0u;
        bool srgb_view = (flags & 4u) != 0u;
        float3 rgb = hdr ? pq_to_nits(col.rgb) : (srgb_view ? col.rgb : srgb_to_linear(col.rgb));
        // Only neutralise the excess shared by red and green. Limit the
        // blue lift to 30% of its light so saturated yellows stay yellow.
        float lift = reduction * clamp(min(rgb.r, rgb.g) - rgb.b, 0.0, 0.30 * rgb.b);
        // Subtract the added luminance in BT.2020 or BT.709, respectively.
        rgb += lift * (float3(0.0, 0.0, 1.0) - (hdr ? 0.0593 : 0.0722));
        if (lift > 0.0 || srgb_view)
            col.rgb = hdr ? nits_to_pq(rgb) : linear_to_srgb(rgb);
    }
    return col;
}
// RenoDX HDR: the scene's light with a slight toe under middle grey, and what
// is brighter than the paper white rolled off toward the display's peak by its
// luminance, so that its hue stays; only near the peak a little goes to white.
// The paper white itself stays where it is. After RenoDX's RenoDRT
// (clshortfuse/renodx, MIT), as Tequila v0.8.2 has it.
float3 renodx(float3 nits, float3 luminance) {
    float pw = max(paper_white_nits, 80.0);
    float3 norm = clamp(nits, 0.0, 65504.0) / pw;
    float yn = dot(norm, luminance);
    float peak_ratio = max(peak_nits, pw * 2.0) / pw;
    float y_toe = yn < 0.18 ? 0.18 * pow(max(yn / 0.18, 0.0), 1.04) : yn;
    float y_out = y_toe <= 1.0 ? y_toe
        : 1.0 + (peak_ratio - 1.0) * (1.0 - exp(-(y_toe - 1.0) / max(peak_ratio - 1.0, 0.25)));
    float3 kept = norm * (y_out / max(yn, 1e-6));
    float blowout = smoothstep(peak_ratio * 0.7, peak_ratio * 1.15, yn) * 0.15;
    return clamp(lerp(kept, y_out.xxx, blowout), 0.0, peak_ratio) * pw;
}
// flags & 4: the scene is linear, in nits over ACEScg's primaries (the title's
// before its output pass); else PQ over BT.2020 (the picture it presents).
float4 graded(Corner c) : SV_Target {
    float4 col = plane.Load(int3(c.at.xy, 0));
    if ((flags & 4u) != 0u)
        return float4(renodx(col.rgb, float3(0.2722287, 0.6740818, 0.0536895)), col.a);
    return float4(nits_to_pq(renodx(pq_to_nits(col.rgb), float3(0.2627, 0.6780, 0.0593))), col.a);
}
float4 texel(Corner c) : SV_Target {
    float4 col = plane.Sample(stretch, c.uv);
    // flags & 2: SDR UI plane over HDR10 PQ back buffer (un-premultiply before sRGB->PQ, then re-premultiply)
    if ((flags & 2u) != 0u) {
        float alpha = saturate(col.a);
        float3 straight = col.rgb / max(alpha, 1e-4);
        float3 lin709 = pow(saturate(straight), 2.2);
        float3 lin2020 = float3(
            0.6274039 * lin709.r + 0.3292830 * lin709.g + 0.0433131 * lin709.b,
            0.0690973 * lin709.r + 0.9195404 * lin709.g + 0.0113623 * lin709.b,
            0.0163914 * lin709.r + 0.0880133 * lin709.g + 0.8955953 * lin709.b
        );
        col.rgb = nits_to_pq(lin2020 * paper_white_nits) * alpha;
        col.a = alpha;
    }
    return col;
}
"#);

/// Views of planes, in a heap of ours used as a ring: a view lasts until
/// its list has run, and a present records one for each plane it draws.
const VIEWS: u32 = 64;

/// What the planes are drawn with: the heap of their views, the root
/// signature, and a pipeline for each back buffer format and pass kind
/// (`None`: the host refused).
struct Pass {
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
    root: ID3D12RootSignature,
    made: Mutex<Vec<(i32, PassKind, Option<ID3D12PipelineState>)>>,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn pass(device: &ID3D12Device) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| match Pass::new(device) {
        Ok(pass) => Some(pass),
        Err(e) => {
            tracing::warn!(error = %e, "present planes: nothing to draw them with, only the first is shown, if it has the window's size");
            None
        }
    })
    .as_ref()
}

impl Pass {
    fn new(device: &ID3D12Device) -> windows::core::Result<Pass> {
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let range = D3D12_DESCRIPTOR_RANGE {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
            NumDescriptors: 1,
            BaseShaderRegister: 0,
            RegisterSpace: 0,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
        };
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: 1, pDescriptorRanges: &range },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0,
                        RegisterSpace: 0,
                        Num32BitValues: 4,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            MaxLOD: f32::MAX,
            ShaderRegister: 0,
            RegisterSpace: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        // SAFETY: the description points at the live parameter, range and
        // sampler; the blob's bytes are used before it is dropped; plain
        // heap creation and queries.
        unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
            let blob = blob.ok_or_else(windows::core::Error::empty)?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes)?;
            let views: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: kind,
                NumDescriptors: VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            Ok(Pass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                views,
                next: AtomicU32::new(0),
                root,
                made: Mutex::default(),
            })
        }
    }

    /// Pipeline for the target format and the layer being drawn.
    fn pipeline(&self, device: &ID3D12Device, format: DXGI_FORMAT, kind: PassKind) -> Option<ID3D12PipelineState> {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, _, pipeline)) = made.iter().find(|m| (m.0, m.1) == (format.0, kind)) {
            return pipeline.clone();
        }
        let pipeline = match self.make(device, format, kind) {
            Ok(pipeline) => Some(pipeline),
            Err(e) => {
                tracing::warn!(error = %e, format = format.0, ?kind, "present planes: no pipeline to draw one, it is not shown");
                None
            }
        };
        made.push((format.0, kind, pipeline.clone()));
        pipeline
    }

    fn make(&self, device: &ID3D12Device, format: DXGI_FORMAT, kind: PassKind) -> windows::core::Result<ID3D12PipelineState> {
        use windows::core::s;
        let vs = crate::host::compile(SOURCE, s!("corner"), s!("vs_5_1"))?;
        // The regular scene and UI shaders contain no correction math or branch.
        let entry = match kind {
            PassKind::Corrected => s!("correct_scene"),
            PassKind::Graded => s!("graded"),
            PassKind::Scene | PassKind::Overlay => s!("texel"),
        };
        let ps = crate::host::compile(SOURCE, entry, s!("ps_5_1"))?;
        let blend = kind == PassKind::Overlay;
        let code = |bytes: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() };
        let mut blending = D3D12_BLEND_DESC::default();
        blending.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
            BlendEnable: blend.into(),
            SrcBlend: D3D12_BLEND_ONE,
            DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D12_BLEND_OP_ADD,
            SrcBlendAlpha: D3D12_BLEND_ONE,
            DestBlendAlpha: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D12_BLEND_OP_ADD,
            LogicOp: D3D12_LOGIC_OP_NOOP,
            RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8,
            ..Default::default()
        };
        let mut targets = [DXGI_FORMAT_UNKNOWN; 8];
        targets[0] = format;
        // SAFETY: the description points at live data through the call.
        unsafe {
            let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&self.root),
                VS: code(&vs[..]),
                PS: code(&ps[..]),
                BlendState: blending,
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                RTVFormats: targets,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                ..Default::default()
            };
            device.CreateGraphicsPipelineState(&desc)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PassKind {
    Scene,
    Overlay,
    Corrected,
    Graded,
}

impl Layer {
    fn kind(&self) -> PassKind {
        match self {
            Self::Scene => PassKind::Scene,
            Self::Overlay => PassKind::Overlay,
            Self::Corrected(_) => PassKind::Corrected,
            Self::Graded { .. } => PassKind::Graded,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Layer {
    Scene,
    Overlay,
    Corrected(f32),
    /// RenoDX HDR's grading of the scene ([`grading`]): `linear` for the
    /// title's scene before its output pass, else the PQ picture it presents;
    /// paper white and the display's peak in nits.
    Graded { linear: bool, white: f32, peak: f32 },
}

/// Records into `list`, a list of the layer's own, the draw of `plane`
/// over all of `back`: `back` a render target of `size` and `format`,
/// `plane` readable by pixel shaders and viewed as `viewed`; overlays blend
/// over what `back` holds, scenes replace it. The draw sets the list's
/// descriptor heap, root signature, pipeline, target, viewport, scissor
/// and topology and puts none of them back. False if nothing was drawn.
pub(crate) fn record(
    host: &crate::host::Host,
    list: &ID3D12GraphicsCommandList,
    back: &ID3D12Resource,
    size: [u32; 2],
    format: DXGI_FORMAT,
    plane: &ID3D12Resource,
    viewed: DXGI_FORMAT,
    layer: Layer,
) -> bool {
    let Some(pass) = pass(&host.device) else { return false };
    let Some(pipeline) = pass.pipeline(&host.device, format, layer.kind()) else { return false };
    draw(pass, &host.device, list, &pipeline, host.rtv(0, Some(back), None), size, plane, viewed, layer, crate::hdr::hdr_active());
    true
}

fn draw(
    pass: &Pass,
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    pipeline: &ID3D12PipelineState,
    target: D3D12_CPU_DESCRIPTOR_HANDLE,
    size: [u32; 2],
    plane: &ID3D12Resource,
    viewed: DXGI_FORMAT,
    layer: Layer,
    hdr: bool,
) {
    let slot = pass.next.fetch_add(1, Ordering::Relaxed) % VIEWS;
    let view = D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: viewed,
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D12_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1, ..Default::default() },
        },
    };
    let cpu = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: pass.cpu + (slot * pass.step) as usize };
    let gpu = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: pass.gpu + u64::from(slot * pass.step) };
    // SAFETY: an open list; a slot of our heap; live resources and objects
    // (the pass's own live as long as the process).
    unsafe {
        device.CreateShaderResourceView(plane, Some(&view), cpu);
        crate::shows::wrote(cpu, Some(plane), "as a pass's view of a plane");
        list.SetDescriptorHeaps(&[Some(pass.views.clone())]);
        list.SetGraphicsRootSignature(&pass.root);
        list.SetPipelineState(pipeline);
        list.SetGraphicsRootDescriptorTable(0, gpu);
        let constants = if let Layer::Graded { linear, white, peak } = layer {
            [white.to_bits(), if linear { LINEAR } else { 0 }, 0.0f32.to_bits(), peak.to_bits()]
        } else {
            let blend = matches!(layer, Layer::Overlay);
            let mut flags: u32 = if hdr && blend {
                2
            } else if hdr {
                1
            } else {
                0
            };
            let reduction = if let Layer::Corrected(strength) = layer {
                if matches!(
                    viewed,
                    DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
                ) {
                    flags |= 4;
                }
                strength
            } else {
                0.0
            };
            [
                crate::hdr::paper_white().to_bits(),
                flags,
                reduction.to_bits(),
                0.0f32.to_bits(),
            ]
        };
        list.SetGraphicsRoot32BitConstants(1, constants.len() as u32, constants.as_ptr().cast(), 0);
        list.OMSetRenderTargets(1, Some(&target), false, None);
        list.RSSetViewports(&[D3D12_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: size[0] as f32,
            Height: size[1] as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        }]);
        list.RSSetScissorRects(&[RECT {
            left: 0,
            top: 0,
            right: size[0] as i32,
            bottom: size[1] as i32,
        }]);
        list.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY(
            4,
        ));
        list.DrawInstanced(3, 1, 0, 0);
    }
}

/// `graded`'s flag: the scene is linear, before the title's output pass.
const LINEAR: u32 = 4;

/// RenoDX HDR's grading as it stands now: the paper white the interface is
/// shown at, and the display's peak.
pub(crate) fn grading(linear: bool) -> Layer {
    Layer::Graded { linear, white: crate::hdr::paper_white(), peak: crate::hdr::peak_nits() }
}

/// Whether the scene is graded now: RenoDX HDR asked for, and the swap chain
/// in HDR10. False for good in the other modes, which stay as they are.
#[inline]
pub(crate) fn grades() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(crate::hdr::is_renodx) && crate::hdr::hdr_active()
}

/// Presents seen by [`grade_at_present`], and how many there had been, plus
/// one, when the title last laid its interface over the scene itself (0: never).
static PRESENTS: AtomicU64 = AtomicU64::new(0);
static COMPOSITE: AtomicU64 = AtomicU64::new(0);
/// The title records a frame ahead of the present of the one before: for so
/// many presents behind a composite a picture is taken to have had one.
const COMPOSITE_HOLDS: u64 = 8;

/// Whether a picture has no interface in it, by those two counts.
fn bare(presents: u64, composite: u64) -> bool {
    composite == 0 || presents.saturating_sub(composite - 1) > COMPOSITE_HOLDS
}

/// Whether the picture of this present is to be graded at the present: with
/// RenoDX HDR, where the title laid no interface over it itself (its scene
/// was graded before that, [`grade_scene`]). Counts the present.
pub(crate) fn grade_at_present() -> bool {
    if !grades() {
        return false;
    }
    let presents = PRESENTS.fetch_add(1, Ordering::Relaxed);
    bare(presents, COMPOSITE.load(Ordering::Relaxed))
}

/// The picture of a present was graded ([`grade_at_present`]): said the first time.
pub(crate) fn graded_at_present() {
    graded_first(AT_PRESENT);
}

/// The title's interface composite under HDR10: one triangle that blends the
/// interface over the scene in linear light, in a texture that is not
/// presented (the shaders' content hashes, as `crate::pipeline` names them).
const HDR_COMPOSITE: [&str; 2] = ["88f437208de70cbf", "6cf64d35bc433830"];

/// Whether the shader hashes of a pipeline name both of `pair`'s.
fn names<'a>(hashes: impl Iterator<Item = &'a str> + Clone, pair: &[&str; 2]) -> bool {
    pair.iter().all(|want| hashes.clone().any(|h| h == *want))
}

/// A 2D texture of one level, slice and sample.
fn plain(desc: &D3D12_RESOURCE_DESC) -> bool {
    desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.DepthOrArraySize == 1
        && desc.MipLevels == 1
        && desc.SampleDesc.Count == 1
}

/// The scene of a list graded already: the interface may be drawn in pieces.
static GRADED: Mutex<Vec<(usize, u64, usize)>> = Mutex::new(Vec::new());

/// A copy of the scene for [`grade_scene`] to read: one for all lists. Each
/// writes it before it reads it, on the one graphics queue, and leaves it in
/// the state a copy writes in.
struct SceneCopy {
    size: [u32; 2],
    format: i32,
    texture: ID3D12Resource,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for SceneCopy {}
static SCENE_COPY: Mutex<Option<SceneCopy>> = Mutex::new(None);

/// Why the scene is shown as HDR10 has it, said once.
pub(crate) fn not_graded(why: std::fmt::Arguments) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        tracing::warn!("RenoDX HDR: the scene is shown as HDR10 has it: {why} (said once)");
    }
}

fn graded_first(at: &'static str) {
    static SAID: AtomicU32 = AtomicU32::new(0);
    let bit = if at == AT_COMPOSITE { 1 } else { 2 };
    if SAID.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        let (white, peak) = (crate::hdr::paper_white(), crate::hdr::peak_nits());
        tracing::info!(white, peak, "RenoDX HDR: the scene is graded {at} (first time)");
    }
}
const AT_COMPOSITE: &str = "in front of the title's interface composite";
const AT_PRESENT: &str = "at the present, under the interface's plane";

/// Before a draw with a pipeline of these shader `hashes` into `target`
/// alone, viewed as `view`: if it is the title's interface composite under
/// HDR10, the scene in the target is graded. True if anything was recorded:
/// the list's state is then that of our pass.
pub(crate) fn grade_scene<'a>(
    list: &crate::host::HostList,
    target: crate::object::This,
    view: Option<&D3D12_RENDER_TARGET_VIEW_DESC>,
    hashes: impl Iterator<Item = &'a str> + Clone,
) -> bool {
    use windows::core::Interface;
    if !names(hashes, &HDR_COMPOSITE) {
        return false;
    }
    COMPOSITE.store(PRESENTS.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
    let Some(host) = crate::host::host() else { return false };
    let Some(scene) = crate::resource::host_copy(target) else { return false };
    let key = (std::ptr::from_ref(list) as usize, list.id(), scene.texture.as_raw() as usize);
    let mut done = GRADED.lock().unwrap_or_else(|e| e.into_inner());
    if done.contains(&key) {
        return false;
    }
    // (Whatever comes of it: a second piece finds the first in the scene.)
    done.retain(|k| k.0 != key.0 || k.1 == key.1);
    if done.len() >= 16 {
        done.remove(0);
    }
    done.push(key);
    drop(done);
    // SAFETY: a live texture.
    let desc = unsafe { scene.texture.GetDesc() };
    let layout = list.layout_of_now(&scene, 0);
    if !plain(&desc) || layout != Some(crate::barriers::LAYOUT_RENDER_TARGET) {
        not_graded(format_args!("the interface composite's target is no plain texture drawn into ({layout:?})"));
        return false;
    }
    let format = view.map(|v| v.Format).filter(|f| f.0 != 0).unwrap_or(desc.Format);
    let size = [desc.Width as u32, desc.Height];
    let Some(pass) = pass(&host.device) else { return false };
    let Some(pipeline) = pass.pipeline(&host.device, format, PassKind::Graded) else { return false };
    let mut slot = SCENE_COPY.lock().unwrap_or_else(|e| e.into_inner());
    let copy = match slot.as_ref().filter(|c| (c.size, c.format) == (size, desc.Format.0)) {
        Some(copy) => copy.texture.clone(),
        None => {
            let state = D3D12_RESOURCE_STATE_COPY_DEST;
            let made = match crate::dlss::nr::texture(host, size, desc.Format, D3D12_RESOURCE_FLAG_NONE, state) {
                Ok(made) => made,
                Err(e) => {
                    not_graded(format_args!("no {}x{} texture of format {} ({e})", size[0], size[1], desc.Format.0));
                    return false;
                }
            };
            // (The one before lives on with the lists that keep it.)
            *slot = Some(SceneCopy { size, format: desc.Format.0, texture: made.clone() });
            made
        }
    };
    drop(slot);
    // (The title's barriers still held back go first: they are what ends the
    // scene's writes.)
    list.flush_pending_barriers();
    list.note_gpu_work();
    crate::cardzones::own(list, "layer: RenoDX HDR's grading of the scene");
    let layout = crate::barriers::LAYOUT_RENDER_TARGET;
    let [to, back] = crate::barriers::around(&scene.texture, crate::barriers::WHOLE, layout, crate::barriers::ACCESS_COPY_SOURCE);
    crate::barriers::record_textures(&list.list, std::slice::from_ref(&to));
    // SAFETY: an open list; both in a copy's layouts in it; same size, one
    // level, the same format.
    unsafe { list.list.CopyResource(&copy, &scene.texture) };
    crate::barriers::record_textures(&list.list, std::slice::from_ref(&back));
    let [read, rest] = [D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COPY_DEST];
    let rtv = host.rtv(0, Some(&scene.texture), view);
    // SAFETY: an open list; our copy, in the state a copy writes in.
    unsafe { list.list.ResourceBarrier(&[crate::host::transition(&copy, rest, read)]) };
    draw(pass, &host.device, &list.list, &pipeline, rtv, size, &copy, format, grading(true), true);
    // SAFETY: as above.
    unsafe { list.list.ResourceBarrier(&[crate::host::transition(&copy, read, rest)]) };
    list.keep(&copy);
    list.hold(Box::new(scene));
    graded_first(AT_COMPOSITE);
    true
}

#[cfg(all(test, windows))]
#[test]
fn color_filter_and_overlay_shader_compiles() {
    use windows::core::s;
    crate::host::compile(SOURCE, s!("corner"), s!("vs_5_1")).unwrap();
    crate::host::compile(SOURCE, s!("texel"), s!("ps_5_1")).unwrap();
    crate::host::compile(SOURCE, s!("correct_scene"), s!("ps_5_1")).unwrap();
    crate::host::compile(SOURCE, s!("graded"), s!("ps_5_1")).unwrap();
}

#[cfg(all(test, windows))]
mod tests;
