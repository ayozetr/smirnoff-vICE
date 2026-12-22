//! What the system's count of the card's memory leaves out: the pages an
//! allocation takes past its bytes, and what the system has already moved
//! off the card.
//!
//! **Tails.** NVIDIA's driver backs an allocation of its own larger than
//! [`PAGE`] (a committed resource, a heap) with whole pages of 2 MiB. DXGI,
//! the graphics kernel and nvidia-smi count the bytes asked for only. The
//! card is full before any of them says so. Measured on an RTX 5080 Laptop
//! (16 GB, a budget of 15,235 MB, driver 621.01) by filling it with
//! allocations of one size until the system moved the first of them away:
//!
//! | each (BC7 textures with all levels) | counted | taken | counted when full |
//! |---|---|---|---|
//! | a buffer or a heap of 2.06 MB | 2.06 MB | 4 MB | 8,226 MB |
//! | 2048x1024 | 2.7 MB | 4 MB | 10,544 MB |
//! | 4096x2048 | 10.7 MB | 12 MB | 13,860 MB |
//! | 2048x2048 | 5.4 MB | 6 MB | 14,113 MB |
//! | 1024x1024, the driver packs them | 1.4 MB | 1.4 MB | the budget |
//! | 2048x1024 placed in heaps of 128 MiB | 2.7 MB | 2.7 MB | the budget |
//!
//! The layer fills the card up to its target on purpose (the streamed pool's
//! elastic budget, the kept mips), so by that count it can fill it past its
//! end.
//!
//! **Moved memory.** Past its end nothing fails. The system keeps some of
//! the process's memory in the PC's, and DXGI goes on counting it as on the
//! card. The card then reads it 40 to 50 times slower (one pass over 256 MB:
//! 367 to 459 ms instead of 9), and an allocation made meanwhile waits for
//! that pass under the driver's lock. The memory comes back late or not at
//! all.
//!
//! So [`past_count`] is added to the use the layer goes by
//! (`crate::cardmem::fresh_figures`). The memory summary and each hitch say
//! the room really left on the card and the memory moved off it.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The page that backs an allocation of its own past this size.
const PAGE: u64 = 2 << 20;

/// Room left on the card for the tails nothing here can count: the
/// driver's own allocations, NGX's and other programs'.
const UNCOUNTED: u64 = 256 << 20;

/// The most that moved memory adds to the use. It asks for room to bring
/// the memory back, but some of it may stay away with room on the card, and
/// must not hold the layer under pressure for the rest of the run.
const MOST_MOVED: u64 = 256 << 20;

/// What an allocation of its own of `bytes` takes of the card past them.
fn tail(bytes: u64) -> u64 {
    if bytes > PAGE {
        bytes.next_multiple_of(PAGE) - bytes
    } else {
        0
    }
}

/// The [`tail`]s of the allocations alive on the card (`crate::hostmem`).
static TAILS: AtomicU64 = AtomicU64::new(0);

/// An allocation of its own of `bytes` was made on the card.
pub(crate) fn made(bytes: u64) {
    TAILS.fetch_add(tail(bytes), Relaxed);
}

/// An allocation [`made`] counted is gone.
pub(crate) fn gone(bytes: u64) {
    TAILS.fetch_sub(tail(bytes), Relaxed);
}

/// The bytes the card gives up past the counted ones; 0 where the driver
/// is not known to back allocations with whole pages.
pub(crate) fn tails() -> u64 {
    if crate::vendor::policy().whole_card_pages {
        TAILS.load(Relaxed)
    } else {
        0
    }
}

/// The graphics kernel's figures that DXGI does not give, in bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Kernel {
    /// The card's own memory, and what every program has on it.
    pub(crate) card: u64,
    pub(crate) committed: u64,
    /// This process's memory on the card, and what it asked for there but
    /// the system keeps in the PC's memory.
    pub(crate) own: u64,
    pub(crate) moved: u64,
}

impl Kernel {
    /// What is left of the card, with `tails` bytes taken past the counts.
    fn room(self, tails: u64) -> u64 {
        self.card
            .saturating_sub(self.committed)
            .saturating_sub(tails)
    }
}

/// What to add to the system's count of the use, so that a use held under
/// `budget` is also held on the card. The budget itself leaves a part of
/// the card unused, and tails that fit there cost nothing.
fn past_count_of(kernel: Option<Kernel>, tails: u64, budget: u64) -> u64 {
    let Some(k) = kernel else { return tails };
    let others = k.committed.saturating_sub(k.own);
    let past_budget = k
        .card
        .saturating_sub(others)
        .saturating_sub(budget)
        .saturating_sub(UNCOUNTED);
    tails
        .saturating_sub(past_budget)
        .saturating_add(k.moved.min(MOST_MOVED))
}

/// What the last [`past_count`] added, for the log.
static ADDED: AtomicU64 = AtomicU64::new(0);

/// [`past_count_of`] now, for the `budget` the use is held under
/// (`crate::cardmem::effective_budget`). Some ten microseconds: the kernel
/// answers without the driver, also while the driver is held up.
pub(crate) fn past_count(budget: u64) -> u64 {
    if budget == 0 || !counted() {
        return 0;
    }
    let past = past_count_of(kernel(), tails(), budget);
    ADDED.store(past, Relaxed);
    past
}

/// What the last [`past_count`] added, in bytes.
pub(crate) fn added() -> u64 {
    ADDED.load(Relaxed)
}

/// The room on the card and the memory moved off it now, in MB, for the
/// log. `None` where the system does not say. Also taken where
/// [`past_count`] adds nothing, so runs with and without it compare.
pub(crate) fn now_mb() -> [Option<u64>; 2] {
    let k = kernel();
    [k.map(|k| k.room(tails()) >> 20), k.map(|k| k.moved >> 20)]
}

/// Whether the use counts them: where allocations are known to take whole
/// pages, unless `LARP_CARD_PAGES` is `0`, `off`, `false` or `no` (the
/// system's count alone, as before).
fn counted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::vendor::policy().whole_card_pages
        && *ON.get_or_init(|| {
            crate::perf_flags::env_default_on(
                "LARP_CARD_PAGES",
                "the card's use counts whole pages and moved memory",
            )
        })
}

#[cfg(windows)]
mod query {
    use super::Kernel;
    use std::sync::OnceLock;
    use windows_sys::Wdk::Graphics::Direct3D::*;
    use windows_sys::Win32::Foundation::LUID;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    /// The host's adapter, once there is a host.
    fn adapter() -> Option<LUID> {
        static ADAPTER: OnceLock<LUID> = OnceLock::new();
        if let Some(luid) = ADAPTER.get() {
            return Some(*luid);
        }
        let host = crate::host::host()?;
        // SAFETY: a plain query on a live device.
        let luid = unsafe { host.device.GetAdapterLuid() };
        Some(*ADAPTER.get_or_init(|| LUID {
            LowPart: luid.LowPart,
            HighPart: luid.HighPart,
        }))
    }

    /// One answer of the graphics kernel about this process and `adapter`.
    pub(super) fn ask(
        adapter: LUID,
        what: D3DKMT_QUERYSTATISTICS_TYPE,
        of: D3DKMT_QUERYSTATISTICS_0,
    ) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
        // SAFETY: a pseudo handle of our own process, nothing to close.
        let process = unsafe { GetCurrentProcess() };
        let mut query = D3DKMT_QUERYSTATISTICS {
            Type: what,
            AdapterLuid: adapter,
            hProcess: process,
            Anonymous: of,
            ..Default::default()
        };
        // SAFETY: a whole query of ours. The call writes its answer into it,
        // though its declaration takes a const pointer.
        let status = unsafe { D3DKMTQueryStatistics(&raw mut query) };
        (status >= 0).then_some(query.QueryResult)
    }

    fn segment(adapter: LUID, id: u32) -> Option<D3DKMT_QUERYSTATISTICS_SEGMENT_INFORMATION> {
        let of = D3DKMT_QUERYSTATISTICS_0 {
            QuerySegment: D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT { SegmentId: id },
        };
        // SAFETY: the kernel answered this question, so this member is set.
        ask(adapter, D3DKMT_QUERYSTATISTICS_SEGMENT, of).map(|r| unsafe { r.SegmentInformation })
    }

    /// The segment that is the card's own memory: the largest that is not a
    /// window onto the PC's.
    fn own_segment(adapter: LUID) -> Option<u32> {
        static OWN: OnceLock<Option<u32>> = OnceLock::new();
        *OWN.get_or_init(|| {
            let all = ask(adapter, D3DKMT_QUERYSTATISTICS_ADAPTER, Default::default())?;
            // SAFETY: as in `segment`.
            let segments = unsafe { all.AdapterInformation }.NbSegments;
            (0..segments.min(64))
                .filter_map(|id| Some((id, segment(adapter, id)?)))
                .filter(|(_, s)| s.Aperture == 0 && s.CommitLimit != 0)
                .max_by_key(|(_, s)| s.CommitLimit)
                .map(|(id, _)| id)
        })
    }

    pub(super) fn kernel() -> Option<Kernel> {
        of(adapter()?)
    }

    /// This process's and the card's figures on `adapter`.
    pub(super) fn of(adapter: LUID) -> Option<Kernel> {
        let card = segment(adapter, own_segment(adapter)?)?;
        let of = D3DKMT_QUERYSTATISTICS_0 {
            QueryProcessSegmentGroup: D3DKMT_MEMORY_SEGMENT_GROUP_LOCAL,
        };
        // SAFETY: as in `segment`.
        let own = ask(adapter, D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT_GROUP, of)
            .map(|r| unsafe { r.ProcessSegmentGroupInformation })?;
        Some(Kernel {
            card: card.CommitLimit,
            committed: card.BytesCommitted,
            own: own.Usage,
            moved: own.Demoted.iter().sum(),
        })
    }
}

#[cfg(windows)]
use query::kernel;

#[cfg(not(windows))]
fn kernel() -> Option<Kernel> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1 << 20;

    #[test]
    fn only_allocations_past_a_page_lose_the_rest_of_their_last_one() {
        for bytes in [0, 1, 64 << 10, 1408 << 10, PAGE, 2 * PAGE, 64 * PAGE] {
            assert_eq!(tail(bytes), 0, "{bytes}");
        }
        assert_eq!(tail(PAGE + 1), PAGE - 1);
        // BC7 with every level: 2048x1024, 2048x2048, 4096x2048.
        assert_eq!(tail(2752 << 10), 1344 << 10);
        assert_eq!(tail(5504 << 10), 640 << 10);
        assert_eq!(tail(10944 << 10), 1344 << 10);
    }

    /// The figures of the card the tails were measured on.
    fn card(own: u64, moved: u64) -> Kernel {
        Kernel {
            card: 16003 * MIB,
            committed: (225 + own) * MIB,
            own: own * MIB,
            moved: moved * MIB,
        }
    }

    #[test]
    fn tails_count_only_past_the_part_of_the_card_the_budget_leaves() {
        let budget = 15235 * MIB;
        // 16003 - 225 of other programs' - the budget - 256 kept: 287 MB.
        assert_eq!(past_count_of(Some(card(14000, 0)), 0, budget), 0);
        assert_eq!(past_count_of(Some(card(14000, 0)), 287 * MIB, budget), 0);
        assert_eq!(
            past_count_of(Some(card(14000, 0)), 1200 * MIB, budget),
            913 * MIB
        );
        // A use under the budget by this count is on the card with its tails.
        for tails in [0, 287, 1200, 4000] {
            let used = budget - past_count_of(Some(card(14000, 0)), tails * MIB, budget);
            assert!(
                used + tails * MIB + 225 * MIB
                    <= 16003 * MIB - if tails > 287 { UNCOUNTED } else { 0 }
            );
        }
        // Without the kernel's figures all of them count.
        assert_eq!(past_count_of(None, 1200 * MIB, budget), 1200 * MIB);
    }

    #[test]
    fn moved_memory_asks_for_room_but_never_for_more_than_its_bound() {
        let budget = 15235 * MIB;
        assert_eq!(past_count_of(Some(card(14000, 64)), 0, budget), 64 * MIB);
        assert_eq!(
            past_count_of(Some(card(14000, 1300)), 0, budget),
            MOST_MOVED
        );
    }

    #[test]
    fn the_room_is_what_the_card_has_left_past_the_tails() {
        assert_eq!(card(14000, 0).room(0), 1778 * MIB);
        assert_eq!(card(14000, 0).room(1200 * MIB), 578 * MIB);
        assert_eq!(card(15700, 0).room(1200 * MIB), 0);
    }

    /// The kernel's figures of the first real adapter, if there is one.
    #[cfg(windows)]
    #[test]
    fn the_kernel_answers_about_an_adapter_without_a_host() {
        use windows::Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
        };
        use windows_sys::Wdk::Graphics::Direct3D::*;
        // SAFETY: plain creations and queries.
        let luid = unsafe {
            let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else {
                return;
            };
            let real = (0..)
                .map_while(|i| factory.EnumAdapters1(i).ok())
                .filter_map(|a| a.GetDesc1().ok())
                .find(|d| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0);
            let Some(desc) = real else {
                eprintln!("no hardware adapter: skipped");
                return;
            };
            desc.AdapterLuid
        };
        let luid = windows_sys::Win32::Foundation::LUID {
            LowPart: luid.LowPart,
            HighPart: luid.HighPart,
        };
        let Some(all) = query::ask(luid, D3DKMT_QUERYSTATISTICS_ADAPTER, Default::default()) else {
            eprintln!("the graphics kernel gives no statistics: skipped");
            return;
        };
        // SAFETY: the member this question sets.
        let all = unsafe { all.AdapterInformation };
        assert!(
            (1..=64).contains(&all.NbSegments),
            "{} segments",
            all.NbSegments
        );
        assert!(all.NodeCount > 0);
    }

    /// The card with the most memory of its own: filled with allocations of
    /// sizes that lose much of their last page, up to the layer's target.
    /// By this count all of it stays on the card. By the system's count
    /// alone, as before, the target is only reached with hundreds of
    /// megabytes moved off it.
    #[cfg(windows)]
    #[test]
    #[ignore = "fills the memory of an NVIDIA card; run alone"]
    fn a_card_filled_to_the_target_by_this_count_keeps_all_of_it() {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        use windows::Win32::Graphics::Direct3D12::*;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
        use windows::Win32::Graphics::Dxgi::*;
        use windows::core::Interface;
        // SAFETY: plain creations and queries, each checked.
        let (device, adapter, luid) = unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1().expect("factory");
            let adapter = (0..)
                .map_while(|i| factory.EnumAdapters1(i).ok())
                .max_by_key(|a| a.GetDesc1().map_or(0, |d| d.DedicatedVideoMemory))
                .expect("adapter");
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut device)
                .expect("D3D12CreateDevice");
            let luid = adapter.GetDesc1().expect("description").AdapterLuid;
            (
                device.expect("device"),
                adapter.cast::<IDXGIAdapter3>().expect("IDXGIAdapter3"),
                luid,
            )
        };
        let luid = windows_sys::Win32::Foundation::LUID {
            LowPart: luid.LowPart,
            HighPart: luid.HighPart,
        };
        let figures = || {
            let mut own = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            // SAFETY: a plain query that fills our structure.
            unsafe { adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut own) }
                .expect("memory");
            crate::cardmem::Figures {
                budget: own.Budget,
                system: own.Budget,
                used: own.CurrentUsage,
            }
        };
        let properties = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let mut held = Vec::new();
        let mut fill = |count_past: bool| {
            loop {
                let f = figures();
                let k = query::of(luid).expect("the kernel's figures");
                let tails = TAILS.load(Relaxed);
                let past = if count_past {
                    past_count_of(Some(k), tails, f.system)
                } else {
                    0
                };
                if f.used + past >= f.target() {
                    eprintln!(
                        "{}: {} MB by the system's count, target {}, tails {}, added {}, room {}, moved off {} MB",
                        if count_past {
                            "by this count"
                        } else {
                            "by the system's"
                        },
                        f.used / MIB,
                        f.target() / MIB,
                        tails / MIB,
                        past / MIB,
                        k.room(tails) / MIB,
                        k.moved / MIB
                    );
                    return k.moved;
                }
                for bytes in [2112 << 10, 2752 << 10, 5504 << 10, 10944 << 10] {
                    let desc = D3D12_RESOURCE_DESC {
                        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                        Width: bytes,
                        Height: 1,
                        DepthOrArraySize: 1,
                        MipLevels: 1,
                        Format: DXGI_FORMAT_UNKNOWN,
                        SampleDesc: DXGI_SAMPLE_DESC {
                            Count: 1,
                            Quality: 0,
                        },
                        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                        ..Default::default()
                    };
                    let mut buffer: Option<ID3D12Resource> = None;
                    // SAFETY: plain creation.
                    unsafe {
                        device.CreateCommittedResource(
                            &properties,
                            D3D12_HEAP_FLAG_NONE,
                            &desc,
                            D3D12_RESOURCE_STATE_COMMON,
                            None,
                            &mut buffer,
                        )
                    }
                    .expect("buffer");
                    let buffer = buffer.expect("buffer");
                    crate::hostmem::committed(crate::hostmem::Pool::Geometry, &properties, &buffer);
                    held.push(buffer);
                }
            }
        };
        assert_eq!(fill(true), 0, "nothing is moved off the card");
        assert!(
            fill(false) >= 256 * MIB,
            "the system's count alone overfills it"
        );
        drop(held);
        assert_eq!(
            TAILS.load(Relaxed),
            0,
            "each tail is given back with its allocation"
        );
    }
}
