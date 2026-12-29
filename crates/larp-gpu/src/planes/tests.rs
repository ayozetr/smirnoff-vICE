use super::*;
use crate::host::transition;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory4};
use windows::core::Interface;

// Exercise the presentation shader itself. A float target keeps quantization
// out of the transfer-function comparison. Never install the WARP pass in
// the process-wide cache used by the real presenter.
#[test]
fn color_filter_sdr_and_hdr10_pixels() -> windows::core::Result<()> {
    // SAFETY: all command resources live through the blocking fence wait.
    unsafe {
        let adapter = CreateDXGIFactory1::<IDXGIFactory4>()?.EnumWarpAdapter::<IDXGIAdapter>()?;
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
        let device = device.unwrap();
        let pass = Pass::new(&device)?;
        let queue: ID3D12CommandQueue =
            device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())?;
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind)?;
        let rtvs: ID3D12DescriptorHeap =
            device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                NumDescriptors: 1,
                ..Default::default()
            })?;
        let rtv = rtvs.GetCPUDescriptorHandleForHeapStart();
        let rt = D3D12_RESOURCE_STATE_RENDER_TARGET;
        let make = |format, width, height| -> windows::core::Result<ID3D12Resource> {
            let mut texture = None;
            device.CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_DEFAULT,
                    ..Default::default()
                },
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                    Width: width,
                    Height: height,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: format,
                    Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    ..Default::default()
                },
                rt,
                None,
                &mut texture,
            )?;
            Ok(texture.unwrap())
        };

        let format = DXGI_FORMAT_R32G32B32A32_FLOAT;
        let mut signal = 0;
        let mut pixel =
            |source: [f32; 4], layer: Layer, hdr: bool| -> windows::core::Result<[f32; 4]> {
                allocator.Reset()?;
                let list: ID3D12GraphicsCommandList =
                    device.CreateCommandList(0, kind, &allocator, None)?;
                let panel = make(format, 1, 1)?;
                let back = make(format, 1, 1)?;
                device.CreateRenderTargetView(&panel, None, rtv);
                list.ClearRenderTargetView(rtv, &source, None);
                list.ResourceBarrier(&[transition(
                    &panel,
                    rt,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                )]);
                device.CreateRenderTargetView(&back, None, rtv);
                list.ClearRenderTargetView(rtv, &[0.0; 4], None);
                let pipeline = pass.pipeline(&device, format, layer.kind()).unwrap();
                draw(
                    &pass,
                    &device,
                    &list,
                    &pipeline,
                    rtv,
                    [1, 1],
                    &panel,
                    format,
                    layer,
                    hdr,
                );
                list.ResourceBarrier(&[transition(&back, rt, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
                let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
                let mut bytes = 0;
                device.GetCopyableFootprints(
                    &back.GetDesc(),
                    0,
                    1,
                    0,
                    Some(&mut footprint),
                    None,
                    None,
                    Some(&mut bytes),
                );
                let mut readback: Option<ID3D12Resource> = None;
                device.CreateCommittedResource(
                    &D3D12_HEAP_PROPERTIES {
                        Type: D3D12_HEAP_TYPE_READBACK,
                        ..Default::default()
                    },
                    D3D12_HEAP_FLAG_NONE,
                    &D3D12_RESOURCE_DESC {
                        Flags: D3D12_RESOURCE_FLAG_NONE,
                        ..crate::poolheap::buffer_desc(bytes)
                    },
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    None,
                    &mut readback,
                )?;
                let readback = readback.unwrap();
                let dst = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&readback),
                    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                        PlacedFootprint: footprint,
                    },
                };
                let src = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&back),
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                        SubresourceIndex: 0,
                    },
                };
                list.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
                list.Close()?;
                queue.ExecuteCommandLists(&[Some(list.cast()?)]);
                signal += 1;
                queue.Signal(&fence, signal)?;
                fence.SetEventOnCompletion(signal, Default::default())?;
                assert_eq!(fence.GetCompletedValue(), signal);
                let mut data = std::ptr::null_mut();
                readback.Map(0, None, Some(&mut data))?;
                let result = *data.cast::<[f32; 4]>();
                readback.Unmap(0, Some(&D3D12_RANGE::default()));
                Ok(result)
            };

        // Encode independently of the shader, from linear BT.709 or BT.2020 nits.
        for hdr in [false, true] {
            let encode = |v: f64| -> f32 {
                if hdr {
                    let y = (v / 10000.0).powf(2610.0 / 16384.0);
                    ((3424.0 + 2413.0 * 32.0 * y) / (4096.0 + 2392.0 * 32.0 * y))
                        .powf(2523.0 / 32.0) as f32
                } else if v <= 0.0031308 {
                    (12.92 * v) as f32
                } else {
                    (1.055 * v.powf(1.0 / 2.4) - 0.055) as f32
                }
            };
            let scale = if hdr { 1000.0 } else { 1.0 };
            let source = [
                encode(0.9 * scale),
                encode(0.8 * scale),
                encode(0.4 * scale),
                1.0,
            ];
            let overlay = pixel(source, Layer::Overlay, hdr)?;
            assert_eq!(pixel(source, Layer::Scene, hdr)?, source);
            assert_eq!(pixel(source, Layer::Corrected(0.0), hdr)?, source);
            for grey_or_yellow in [[0.5, 0.5, 0.5, 1.0], [1.0, 1.0, 0.0, 1.0]] {
                assert_eq!(
                    pixel(grey_or_yellow, Layer::Corrected(1.0), hdr)?,
                    grey_or_yellow
                );
            }
            for strength in [0.25, 0.5, 0.75, 1.0] {
                let got = pixel(source, Layer::Corrected(strength), hdr)?;
                let lift = 0.12 * f64::from(strength);
                let loss = lift * if hdr { 0.0593 } else { 0.0722 };
                for (channel, linear) in [0.9 - loss, 0.8 - loss, 0.4 + lift - loss]
                    .into_iter()
                    .enumerate()
                {
                    let expected = encode(linear * scale);
                    assert!(
                        (got[channel] - expected).abs() < 0.0001,
                        "HDR {hdr}, {strength}, {got:?}, channel {channel}: {expected}"
                    );
                }
                assert_eq!(got[3], 1.0);
            }
            assert_eq!(pixel(source, Layer::Overlay, hdr)?, overlay);
        }

        // RenoDX HDR's grading, of the linear scene and of the PQ picture,
        // against the curve worked out here.
        let (white, peak) = (150.0f32, 1000.0f32);
        let pq = |nits: f64| crate::hdr::pq_encode(nits) as f32;
        for linear in [true, false] {
            let luminance = if linear { ACESCG } else { BT2020 };
            for nits in [
                [0.0, 0.0, 0.0],
                [5.0, 5.0, 5.0],
                [20.0, 12.0, 6.0],
                [100.0, 80.0, 40.0],
                [150.0, 150.0, 150.0],
                [600.0, 300.0, 100.0],
                [3000.0, 2500.0, 2000.0],
                [9000.0, 9000.0, 9000.0],
            ] {
                let source = if linear {
                    [nits[0] as f32, nits[1] as f32, nits[2] as f32, 1.0]
                } else {
                    [pq(nits[0]), pq(nits[1]), pq(nits[2]), 1.0]
                };
                let layer = Layer::Graded { linear, white, peak };
                let got = pixel(source, layer, true)?;
                let wanted = as_renodx(nits, luminance, white.into(), peak.into());
                for channel in 0..3 {
                    if linear {
                        let (got, wanted) = (f64::from(got[channel]), wanted[channel]);
                        assert!((got - wanted).abs() <= wanted * 2e-3 + 1e-3, "{nits:?} {channel}: {got}, not {wanted}");
                    } else {
                        let wanted = pq(wanted[channel]);
                        assert!((got[channel] - wanted).abs() < 1e-3, "{nits:?} {channel}: {}, not {wanted}", got[channel]);
                    }
                    assert!(wanted[channel] <= f64::from(peak) * 1.0001, "{nits:?}: brighter than the display");
                }
                assert_eq!(got[3], 1.0, "the alpha stays");
                let y: f64 = nits.iter().zip(luminance).map(|(n, l)| n * l).sum();
                if (0.18..=1.0).contains(&(y / f64::from(white))) {
                    for channel in 0..3 {
                        assert!((got[channel] - source[channel]).abs() <= source[channel] * 2e-3 + 1e-3, "{nits:?} moved");
                    }
                }
            }
        }
    }
    Ok(())
}

const BT2020: [f64; 3] = [0.2627, 0.6780, 0.0593];
const ACESCG: [f64; 3] = [0.2722287, 0.6740818, 0.0536895];

/// `renodx` of the shader, in nits: what the pass is held to.
fn as_renodx(nits: [f64; 3], luminance: [f64; 3], white: f64, peak: f64) -> [f64; 3] {
    let white = white.max(80.0);
    let norm = nits.map(|n| n.clamp(0.0, 65504.0) / white);
    let y: f64 = norm.iter().zip(luminance).map(|(n, l)| n * l).sum();
    let ratio = peak.max(white * 2.0) / white;
    let toe = if y < 0.18 { 0.18 * (y / 0.18).max(0.0).powf(1.04) } else { y };
    let out = if toe <= 1.0 { toe } else { 1.0 + (ratio - 1.0) * (1.0 - (-(toe - 1.0) / (ratio - 1.0).max(0.25)).exp()) };
    let t = ((y - ratio * 0.7) / (ratio * 0.45)).clamp(0.0, 1.0);
    let blowout = t * t * (3.0 - 2.0 * t) * 0.15;
    norm.map(|n| {
        let kept = n * out / y.max(1e-6);
        (kept + (out - kept) * blowout).clamp(0.0, ratio) * white
    })
}

#[test]
fn a_picture_with_the_titles_interface_in_it_is_not_graded_again() {
    assert!(bare(0, 0) && bare(1000, 0), "never a composite");
    assert!(!bare(0, 1), "recorded before the first present");
    for behind in 0..=COMPOSITE_HOLDS {
        assert!(!bare(100 + behind, 101), "{behind}");
    }
    assert!(bare(101 + COMPOSITE_HOLDS, 101), "the interface is a plane again");
    assert!(!bare(99, 101), "recorded ahead of the present");
}

#[test]
fn the_grading_curve_keeps_the_middle_and_stays_under_the_peak() {
    for linear in [false, true] {
        let luminance = if linear { ACESCG } else { BT2020 };
        let middle = as_renodx([100.0, 80.0, 40.0], luminance, 150.0, 1000.0);
        for (got, was) in middle.into_iter().zip([100.0, 80.0, 40.0]) {
            assert!((got - was).abs() < 1e-9, "{got} {was}");
        }
        let bright = as_renodx([20000.0; 3], luminance, 150.0, 1000.0);
        assert!(bright.iter().all(|&n| n <= 1000.0 && n > 800.0), "{bright:?}");
        assert_eq!(as_renodx([0.0; 3], luminance, 150.0, 1000.0), [0.0; 3]);
    }
}
