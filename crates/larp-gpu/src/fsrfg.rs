//! AMD FSR frame generation: the second of [`crate::dlssfg`]'s two
//! generators, through AMD's runtime ([`crate::ffx`]), which runs the newest
//! version the card has (FSR 4's frame generation on the cards that have
//! it, else FSR 3.1's frame interpolation). It generates one frame to each
//! of the title's.
//!
//! It is driven by hand (`frame-interpolation-api.md`, "Dispatch frame
//! generation"): Larp's default scheduling leaves AMD's replacement swap chain unused, because
//! [`crate::dlssfg`] shows and paces the pictures itself. The configuration
//! and the preparation name `FFX_FRAMEGENERATION_FLAG_NO_SWAPCHAIN_CONTEXT_NOTIFY`
//! (the generation has no flags), which keeps the
//! context off the swap chain, as AMD's sample does where it has no
//! replacement swap chain (`fsrapirendermodule.cpp`).
//!
//! A frame of the title's is given to it by three calls, in the order FSR 4
//! requires (`frame-interpolation-ml.md`, "Call order"), all recorded at the
//! title's present on [`crate::dlssfg`]'s list, on the graphics queue
//! (no asynchronous work): the configuration; the preparation, with the
//! frame's depth, motion vectors, jitter and camera, as the title gives
//! them to its own FidelityFX upscaler; and the generation, with the
//! title's picture in and the frame before it out. The three name one
//! frame number, one more than the last frame's: any other step, or a
//! reset, starts the generation anew.
//!
//! The context is not thread-safe (`frame-interpolation-api.md`, "Thread
//! safety"): it is made, used and destroyed under [`crate::dlssfg`]'s lock
//! of its presenting side.
//!
//! With AMD pacing requested, the FidelityFX swap chain invokes generation
//! during Present and composites the interface over both output frames.
//! Based on the implementation in iceboerg00/larp-amd's amd-4.6.1.
//!
//! DittoSR's frame generation is the same three calls on its runtime
//! ([`ffx::Library::Ditto`]), which makes a context of its own (no
//! swap chain) and answers its preparation and generation with its warp.
//! It takes FSR 3.1's preparation (`ffxDispatchDescFrameGenerationPrepare`),
//! not FSR 4's second one: the first's fields are the start of the second's,
//! so the same description is passed with the first's type, and the camera's
//! axes after them are not read.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D12::{D3D12_VIEWPORT, ID3D12CommandQueue, ID3D12GraphicsCommandList, ID3D12Resource};
use windows::Win32::Graphics::Dxgi::{
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FULLSCREEN_DESC, IDXGIFactory, IDXGIFactory2, IDXGISwapChain3, IDXGISwapChain4,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT,
};
use windows::core::Interface;

use crate::ffx::{self, Header, OK, Resource};

/// `FfxApiCreateContextFramegenerationFlags`.
const MOTION_VECTORS_AT_OUTPUT: u32 = 1 << 1;
const MOTION_VECTORS_JITTERED: u32 = 1 << 2;
const DEPTH_INVERTED: u32 = 1 << 3;
const HIGH_DYNAMIC_RANGE: u32 = 1 << 5;

/// `FFX_FRAMEGENERATION_FLAG_NO_SWAPCHAIN_CONTEXT_NOTIFY`.
const NO_SWAP_CHAIN: u32 = 1 << 3;

/// `FFX_FRAMEGENERATION_VERSION`: the headers these descriptions are from
/// (4.0.2).
const HEADERS_VERSION: u32 = (4 << 22) | 2;

/// `FfxApiBackbufferTransferFunction`.
const TRANSFER_SRGB: u32 = 0;
const TRANSFER_SCRGB: u32 = 2;

/// `ffxCreateContextDescFrameGeneration`.
#[repr(C)]
struct CreateDesc {
    header: Header,
    flags: u32,
    display: [u32; 2],
    max_render: [u32; 2],
    format: u32,
}

/// `ffxCreateContextDescFrameGenerationVersion`.
#[repr(C)]
struct CreateVersion {
    header: Header,
    version: u32,
}

/// `ffxOverrideVersion`.
#[repr(C)]
struct OverrideVersion {
    header: Header,
    id: u64,
}

/// The version id `LARP_FSR_FG_VERSION` asks for (`3.1`, `4.0.2`: the first version
/// the runtime offers whose name holds it). Unset, blank or `default` prefers 4.0.2.
/// `None` means the requested provider was unavailable; the caller handles fallback.
fn pinned_version(library: ffx::Library, proxy: bool) -> Option<(u64, String)> {
    static PINNED: OnceLock<Option<(u64, String)>> = OnceLock::new();
    static PROXY_PINNED: OnceLock<Option<(u64, String)>> = OnceLock::new();
    let cache = if proxy { &PROXY_PINNED } else { &PINNED };
    cache
        .get_or_init(|| {
            let asked = std::env::var("LARP_FSR_FG_VERSION").unwrap_or_default();
            let asked = match asked.trim() {
                value if !value.is_empty() && !value.eq_ignore_ascii_case("default") => value,
                // Prefer the tested 4.0.2 frame-generation provider in either pacing mode.
                _ => "4.0.2",
            };
            let offered = ffx::versions(library, ffx::CREATE_FRAMEGENERATION);
            let found = offered.iter().find(|(_, name)| name.contains(asked)).cloned();
            match &found {
                Some((_, name)) => tracing::info!(version = %name, proxy, "FSR frame generation: using a pinned provider"),
                None if proxy => tracing::warn!(asked, "FSR frame generation: the requested provider is unavailable; using Larp pacing"),
                None => tracing::warn!(
                    asked,
                    offered = ?offered.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
                    "FSR frame generation: LARP_FSR_FG_VERSION names no version the card offers; the newest is taken"
                ),
            }
            found
        })
        .clone()
}

/// `ffxConfigureDescFrameGeneration`.
#[repr(C)]
struct Configure {
    header: Header,
    swap_chain: *mut c_void,
    present_callback: *const c_void,
    present_callback_context: *mut c_void,
    generation_callback: *const c_void,
    generation_callback_context: *mut c_void,
    enabled: bool,
    allow_async: bool,
    hudless: Resource,
    flags: u32,
    only_generated: bool,
    rect: [i32; 4],
    frame: u64,
}

/// `ffxDispatchDescFrameGenerationPrepareV2`.
#[repr(C)]
struct Prepare {
    header: Header,
    frame: u64,
    flags: u32,
    list: *mut c_void,
    render: [u32; 2],
    jitter: [f32; 2],
    vectors_scale: [f32; 2],
    frame_ms: f32,
    reset: bool,
    near: f32,
    far: f32,
    fov: f32,
    meters: f32,
    depth: Resource,
    vectors: Resource,
    position: [f32; 3],
    up: [f32; 3],
    right: [f32; 3],
    forward: [f32; 3],
}

/// `ffxDispatchDescFrameGeneration`.
#[repr(C)]
struct Generate {
    header: Header,
    list: *mut c_void,
    picture: Resource,
    outputs: [Resource; 4],
    count: u32,
    reset: bool,
    transfer: u32,
    luminance: [f32; 2],
    rect: [i32; 4],
    frame: u64,
}

/// `FfxApiEffectMemoryUsage` and `ffxQueryDescFrameGenerationGetGPUMemoryUsage`.
#[repr(C)]
#[derive(Default)]
struct MemoryUsage {
    total: u64,
    aliasable: u64,
}

#[repr(C)]
struct MemoryQuery {
    header: Header,
    usage: *mut MemoryUsage,
}

// The headers' layouts on x64.
const _: () = {
    assert!(std::mem::size_of::<Resource>() == 48);
    assert!(std::mem::size_of::<CreateDesc>() == 40);
    assert!(std::mem::size_of::<Configure>() == 144);
    assert!(std::mem::size_of::<Prepare>() == 232);
    assert!(std::mem::size_of::<Generate>() == 312);
};

/// The context's creation flags for these inputs and pictures; a context
/// is made again when they change.
pub(crate) fn flags(depth_inverted: bool, vectors_jittered: bool, vectors_at_output: bool, picture: DXGI_FORMAT) -> u32 {
    let mut flags = 0;
    for (on, flag) in [
        (depth_inverted, DEPTH_INVERTED),
        (vectors_jittered, MOTION_VECTORS_JITTERED),
        (vectors_at_output, MOTION_VECTORS_AT_OUTPUT),
        (hdr(picture), HIGH_DYNAMIC_RANGE),
    ] {
        if on {
            flags |= flag;
        }
    }
    flags
}

/// The swap chain's colour space is left at DXGI's default, which for a
/// half-float picture is linear scRGB: the one picture format of ours that
/// is high dynamic range.
fn hdr(picture: DXGI_FORMAT) -> bool {
    picture == DXGI_FORMAT_R16G16B16A16_FLOAT
}

/// The FSR input size and scene rectangle. With AMD's proxy the input is the
/// composited back buffer, which may be larger than the game's picture.
pub(crate) fn frame_geometry(
    picture: [u32; 2],
    proxy_display: Option<[u32; 2]>,
    viewport: Option<D3D12_VIEWPORT>,
) -> ([u32; 2], [i32; 4]) {
    let display = proxy_display.unwrap_or(picture);
    let [width, height] = display.map(|extent| extent as i32);
    let (Some(_), Some(vp)) = (proxy_display, viewport) else { return (display, [0, 0, width, height]) };
    let x = (vp.TopLeftX.round() as i32).clamp(0, width);
    let y = (vp.TopLeftY.round() as i32).clamp(0, height);
    let right = ((vp.TopLeftX + vp.Width).round() as i32).clamp(x, width);
    let bottom = ((vp.TopLeftY + vp.Height).round() as i32).clamp(y, height);
    (display, [x, y, right - x, bottom - y])
}

/// `ffxCreateContextDescFrameGenerationSwapChainForHwndDX12`.
#[repr(C)]
struct CreateForHwnd {
    header: Header,
    swap_chain: *mut *mut c_void,
    hwnd: HWND,
    desc: *const DXGI_SWAP_CHAIN_DESC1,
    fullscreen: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
    factory: *mut c_void,
    queue: *mut c_void,
}

const _: () = assert!(std::mem::size_of::<CreateForHwnd>() == 64);

/// `ffxCreateContextDescFrameGenerationSwapChainVersionDX12`.
#[repr(C)]
struct SwapChainVersion {
    header: Header,
    version: u32,
}

/// `ffxDispatchDescFrameGenerationSwapChainWaitForPresentsDX12`.
#[repr(C)]
struct WaitForPresents {
    header: Header,
}

/// `FFX_FRAMEGENERATION_SWAPCHAIN_DX12_VERSION` (4.0.0).
const SWAP_CHAIN_VERSION: u32 = 4 << 22;

/// AMD's swap chain was asked for (`LARP_FSR_FG_PROXY=1`).
pub(crate) fn proxy_asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var("LARP_FSR_FG_PROXY").is_ok_and(|v| v.trim() == "1"))
}

/// The active FidelityFX swap-chain context (0: none). The presenter
/// releases it after disabling generation when its window is destroyed.
static SWAP_CONTEXT: AtomicUsize = AtomicUsize::new(0);
static PROXY_FAILED: AtomicBool = AtomicBool::new(false);
static PROXY_RELEASE_FAILED: AtomicBool = AtomicBool::new(false);
static GENERATION_ERROR: AtomicU32 = AtomicU32::new(OK);

/// An SDK failure that prevents safely presenting again on the proxy.
pub(crate) fn proxy_failed() -> bool {
    PROXY_FAILED.load(Relaxed)
}

/// Whether the SDK failed to release its HWND swap chain.
pub(crate) fn proxy_release_failed() -> bool {
    PROXY_RELEASE_FAILED.load(Relaxed)
}

/// A failure reported by the generation callback on the last Present.
pub(crate) fn take_generation_error() -> Option<u32> {
    let result = GENERATION_ERROR.swap(OK, Relaxed);
    (result != OK).then_some(result)
}

/// Whether the layer's swap chain is AMD's: FSR frame generation is then
/// given to it rather than generated and paced by the layer.
pub(crate) fn proxy() -> bool {
    SWAP_CONTEXT.load(Relaxed) != 0
}

/// Makes AMD's replacement swap chain directly for the window. Creating it
/// before a DXGI swap chain avoids transferring ownership of an existing
/// HWND swap chain to an API that may release it even on failure.
pub(crate) fn create_swap_chain(
    factory: &IDXGIFactory2,
    queue: &ID3D12CommandQueue,
    hwnd: HWND,
    desc: &DXGI_SWAP_CHAIN_DESC1,
) -> Option<IDXGISwapChain3> {
    if proxy_failed() {
        return None;
    }
    let Some(api) = ffx::api(ffx::Library::Amd) else {
        tracing::warn!("FSR frame generation: AMD pacing needs the FidelityFX runtime");
        return None;
    };
    pinned_version(ffx::Library::Amd, true)?;
    let factory = factory.cast::<IDXGIFactory>().ok()?;
    let kind = ffx::CREATE_FGSWAPCHAIN_FOR_HWND_DX12;
    let offered = ffx::versions(ffx::Library::Amd, kind);
    // The 4.0 swap chain has caused device loss on RX 9070 XT during
    // setup. The 3.1 swap chain supports the explicit 4.0 FG provider too.
    let Some((provider_id, provider_name)) = offered.iter().find(|(_, name)| name.starts_with("3.1")) else {
        tracing::warn!("FSR frame generation: no compatible AMD swap-chain provider; using Larp pacing");
        return None;
    };
    tracing::info!(provider = %provider_name, "FSR frame generation: requesting AMD's swap chain");
    let mut raw = std::ptr::null_mut();
    let mut version = SwapChainVersion {
        header: Header::new(ffx::CREATE_FGSWAPCHAIN_VERSION_DX12),
        version: SWAP_CHAIN_VERSION,
    };
    let mut override_version = OverrideVersion {
        header: Header { kind: ffx::OVERRIDE_VERSION, next: &mut version.header },
        id: *provider_id,
    };
    let mut request = CreateForHwnd {
        header: Header { kind, next: &mut override_version.header },
        swap_chain: &mut raw,
        hwnd,
        desc,
        fullscreen: std::ptr::null(),
        factory: factory.as_raw(),
        queue: queue.as_raw(),
    };
    let mut handle: ffx::Context = std::ptr::null_mut();
    // SAFETY: the description, window, queue and factory are valid for the call.
    let result = unsafe { (api.create)(&mut handle, &mut request.header, std::ptr::null()) };
    // SAFETY: any swap chain the runtime wrote is a COM reference handed to us.
    let chain = (!raw.is_null()).then(|| unsafe { IDXGISwapChain4::from_raw(raw) });
    if result == OK && !handle.is_null()
        && let Some(swap_chain) = chain.as_ref().and_then(|chain| chain.cast::<IDXGISwapChain3>().ok())
    {
        SWAP_CONTEXT.store(handle as usize, Relaxed);
        tracing::info!(provider = %provider_name, "FSR frame generation: AMD's swap chain enabled");
        return Some(swap_chain);
    }
    drop(chain);
    if !handle.is_null() {
        // SAFETY: no presents were made on the newly created context.
        unsafe { (api.destroy)(&mut handle, std::ptr::null()) };
    }
    tracing::warn!(result, "FSR frame generation: AMD's swap chain could not be made; using Larp pacing");
    None
}

/// AMD's swap chain calls this during Present to record frame generation
/// (`FfxApiFrameGenerationDispatchFunc`). The handle is the user context.
unsafe extern "C" fn generation_callback(params: *mut Header, context: *mut c_void) -> u32 {
    let mut handle: ffx::Context = context;
    let result = ffx::api(ffx::Library::Amd).map_or(ffx::ERROR, |api| {
        // SAFETY: the runtime's description and our configured context.
        unsafe { (api.dispatch)(&mut handle, params) }
    });
    if result != OK {
        // The swap chain can read the count even when dispatch failed.
        // SAFETY: the SDK owns the writable descriptor through the callback.
        if unsafe { params.as_ref() }.is_some_and(|header| header.kind == ffx::DISPATCH_FRAMEGENERATION) {
            unsafe { (*params.cast::<Generate>()).count = 0 };
        }
        GENERATION_ERROR.store(result, Relaxed);
    }
    result
}

/// The title's UI planes and the layer's panels for one pair of presents.
pub(crate) struct PresentUi {
    pub planes: Vec<(ID3D12Resource, DXGI_FORMAT)>,
    pub panels: Option<crate::overlay::PreparedPanels>,
    /// Retain the colour input while a proxy frame can still consume it.
    pub hudless: Option<ID3D12Resource>,
    pub size: [u32; 2],
    pub format: DXGI_FORMAT,
    pub viewport: Option<D3D12_VIEWPORT>,
}

static INTERFACE: Mutex<Option<Arc<PresentUi>>> = Mutex::new(None);

/// The interface drawn over AMD's swap chain's pictures from now on (none:
/// the pictures as they are).
pub(crate) fn set_interface(interface: Option<PresentUi>) {
    let interface = interface.filter(|ui| !ui.planes.is_empty() || ui.panels.is_some() || ui.hudless.is_some());
    *INTERFACE.lock().unwrap_or_else(|e| e.into_inner()) = interface.map(Arc::new);
}

fn wait_for_presents() -> Result<(), u32> {
    let mut swap = SWAP_CONTEXT.load(Relaxed) as ffx::Context;
    if swap.is_null() {
        return Ok(());
    }
    let Some(api) = ffx::api(ffx::Library::Amd) else { return Err(ffx::ERROR) };
    let wait = WaitForPresents { header: Header::new(ffx::DISPATCH_FGSWAPCHAIN_WAIT_FOR_PRESENTS_DX12) };
    // SAFETY: the swap-chain lifetime is serialized with presentation.
    let result = unsafe { (api.dispatch)(&mut swap, &wait.header) };
    if result == OK { Ok(()) } else { Err(result) }
}

/// Finish outstanding reads before rewriting the title's planes or replacing
/// the panel snapshot or HUD-less input. Identical resource references stay live.
pub(crate) fn finish_interface(
    panels: Option<&crate::overlay::PreparedPanels>,
    hudless: Option<&ID3D12Resource>,
) -> Result<(), u32> {
    let in_use = INTERFACE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|ui| !ui.planes.is_empty() || ui.panels.as_ref() != panels || ui.hudless.as_ref() != hudless);
    if in_use {
        wait_for_presents()?;
        set_interface(None);
    }
    Ok(())
}

/// `ffxCallbackDescFrameGenerationPresent`.
#[repr(C)]
struct PresentParams {
    header: Header,
    device: *mut c_void,
    command_list: *mut c_void,
    current: Resource,
    current_ui: Resource,
    output: Resource,
    generated: bool,
    frame: u64,
}

const _: () = assert!(std::mem::size_of::<PresentParams>() == 192);

/// A D3D12 state for an `FfxApiResourceState`.
fn d3d12_state(state: u32) -> windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATES {
    use windows::Win32::Graphics::Direct3D12::*;
    let mut out = D3D12_RESOURCE_STATE_COMMON.0;
    for (bit, d3d) in [
        (1 << 1, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
        (1 << 2, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE),
        (1 << 3, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE),
        (1 << 4, D3D12_RESOURCE_STATE_COPY_SOURCE),
        (1 << 5, D3D12_RESOURCE_STATE_COPY_DEST),
        (1 << 6, D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT),
        (1 << 8, D3D12_RESOURCE_STATE_RENDER_TARGET),
    ] {
        if state & bit != 0 {
            out |= d3d.0;
        }
    }
    D3D12_RESOURCE_STATES(out)
}

/// Render target views of our own for the present callback, which runs on
/// AMD's swap chain's thread and must not share the host's: a ring.
struct Views {
    heap: windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap,
    start: usize,
    step: usize,
    next: AtomicUsize,
}

const VIEW_RING: usize = 16;

fn views(host: &crate::host::Host) -> Option<&'static Views> {
    use windows::Win32::Graphics::Direct3D12::*;
    static VIEWS: OnceLock<Option<Views>> = OnceLock::new();
    VIEWS
        .get_or_init(|| {
            let desc = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                NumDescriptors: VIEW_RING as u32,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
                NodeMask: 0,
            };
            // SAFETY: plain object creation on the host device.
            let heap: ID3D12DescriptorHeap = unsafe { host.device.CreateDescriptorHeap(&desc) }.ok()?;
            // SAFETY: as above.
            let start = unsafe { heap.GetCPUDescriptorHandleForHeapStart() }.ptr;
            let step = unsafe { host.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) } as usize;
            Some(Views { heap, start, step, next: AtomicUsize::new(0) })
        })
        .as_ref()
}

/// Count pictures composited by the SDK, using the callback's real/generated
/// flag. The performance overlay already counted the title's own Presents.
fn count_shown(generated: bool) {
    if generated {
        crate::overlay::perf::presented();
    }
    use std::time::Instant;
    static SINCE: Mutex<Option<(Instant, u32, u32)>> = Mutex::new(None);
    let now = Instant::now();
    let mut held = SINCE.lock().unwrap_or_else(|e| e.into_inner());
    let (start, real, generated_count) = held.get_or_insert((now, 0, 0));
    if generated {
        *generated_count += 1;
    } else {
        *real += 1;
    }
    let seconds = now.saturating_duration_since(*start).as_secs_f64();
    if seconds >= 5.0 {
        tracing::info!(
            real = *real,
            generated = *generated_count,
            "FSR frame generation: AMD's swap chain composited {:.1} pictures a second",
            f64::from(*real + *generated_count) / seconds
        );
        *held = Some((now, 0, 0));
    }
}

/// AMD's swap chain calls this for every picture it shows, real or
/// generated (`FfxApiPresentCallbackFunc`), to put it into the buffer that
/// is presented: copied, with the interface drawn over it. Without it the
/// swap chain copies the picture as it is.
unsafe extern "C" fn present_callback(params: *mut PresentParams, _context: *mut c_void) -> u32 {
    use windows::Win32::Graphics::Direct3D12::*;
    let Some(host) = crate::host::host() else { return ffx::ERROR };
    // SAFETY: the runtime's description, live through the call.
    let Some(p) = (unsafe { params.as_ref() }) else { return ffx::ERROR };
    // SAFETY: borrowed pointers the runtime gives for the call.
    let (Some(list), Some(current), Some(output)) = (unsafe {
        (
            ID3D12GraphicsCommandList::from_raw_borrowed(&p.command_list),
            ID3D12Resource::from_raw_borrowed(&p.current.resource),
            ID3D12Resource::from_raw_borrowed(&p.output.resource),
        )
    }) else {
        return ffx::ERROR;
    };
    let (current_state, output_state) = (d3d12_state(p.current.state), d3d12_state(p.output.state));
    let interface = INTERFACE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let out_size = [p.output.description.width, p.output.description.height];
    let interface = interface.filter(|i| i.size == out_size);
    let to = |resource: &ID3D12Resource, from: D3D12_RESOURCE_STATES, to: D3D12_RESOURCE_STATES| {
        if from != to {
            // SAFETY: an open list the runtime gave and its resources.
            unsafe { list.ResourceBarrier(&[crate::host::transition(resource, from, to)]) };
        }
    };
    to(current, current_state, D3D12_RESOURCE_STATE_COPY_SOURCE);
    to(output, output_state, D3D12_RESOURCE_STATE_COPY_DEST);
    // SAFETY: as above.
    unsafe { list.CopyResource(output, current) };
    let mut last = D3D12_RESOURCE_STATE_COPY_DEST;
    if let Some(interface) = interface.as_deref()
        && let Some(views) = views(host)
    {
        let slot = views.next.fetch_add(1, Relaxed) % VIEW_RING;
        let target = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: views.start + slot * views.step };
        // SAFETY: a slot of our own heap and the runtime's live buffer.
        unsafe { host.device.CreateRenderTargetView(output, None, target) };
        let _ = &views.heap;
        if !interface.planes.is_empty() {
            to(output, last, D3D12_RESOURCE_STATE_RENDER_TARGET);
            last = D3D12_RESOURCE_STATE_RENDER_TARGET;
            for (plane, viewed) in &interface.planes {
                crate::planes::record_to(host, list, target, interface.size, interface.format, plane, *viewed, true, interface.viewport);
            }
        }
        if let Some(panels) = &interface.panels {
            to(output, last, D3D12_RESOURCE_STATE_COPY_DEST);
            last = D3D12_RESOURCE_STATE_COPY_DEST;
            panels.record(host, list, output, interface.format, interface.size, Some(target));
        }
    }
    to(output, last, output_state);
    to(current, D3D12_RESOURCE_STATE_COPY_SOURCE, current_state);
    count_shown(p.generated);
    OK
}

/// The tested 8-bit SDR output formats for the proxy.
pub(crate) fn proxy_supports(format: DXGI_FORMAT) -> bool {
    matches!(format, DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM)
}

/// Removes the swap-chain context after the presenter has stopped generation.
/// Preserve the runtime's objects when it cannot confirm callbacks have finished.
pub(crate) fn release_proxy() -> bool {
    let mut handle = SWAP_CONTEXT.load(Relaxed) as ffx::Context;
    if handle.is_null() {
        return true;
    }
    let drained = wait_for_presents();
    let Some(api) = ffx::api(ffx::Library::Amd) else { return false };
    let destroyed = drained.is_ok().then(|| {
        // SAFETY: no presents are pending on this context.
        unsafe { (api.destroy)(&mut handle, std::ptr::null()) }
    });
    if destroyed != Some(OK) {
        PROXY_RELEASE_FAILED.store(true, Relaxed);
        tracing::error!(drain = ?drained, destroy = ?destroyed, "FSR frame generation: AMD's swap chain could not be released safely; restart the game");
        return false;
    }
    SWAP_CONTEXT.store(0, Relaxed);
    set_interface(None);
    true
}

/// A frame generation context of the runtime's.
pub(crate) struct Context {
    /// The runtime that made it.
    library: ffx::Library,
    handle: ffx::Context,
    /// The swap chain it was configured onto (0: none).
    configured_onto: AtomicUsize,
    /// The number of the next frame given to it.
    next: AtomicU64,
    /// The version the runtime runs for it, as it names it.
    pub(crate) provider: String,
    /// The card memory it took, in bytes (0: not said).
    pub(crate) memory: u64,
}

// SAFETY: the runtime's handle, used under [`crate::dlssfg`]'s lock.
unsafe impl Send for Context {}
// SAFETY: as above.
unsafe impl Sync for Context {}

impl Context {
    /// Detaches this context before presenting without prepared inputs or
    /// configuring another context on the same swap chain.
    pub(crate) fn pause_proxy(&self) -> bool {
        let onto = self.configured_onto.load(Relaxed);
        if onto == 0 {
            return true;
        }
        let Some(api) = ffx::api(self.library) else { return false };
        let off = Configure {
            header: Header::new(ffx::CONFIGURE_FRAMEGENERATION),
            swap_chain: onto as *mut c_void,
            present_callback: std::ptr::null(),
            present_callback_context: std::ptr::null_mut(),
            generation_callback: std::ptr::null(),
            generation_callback_context: std::ptr::null_mut(),
            enabled: false,
            allow_async: false,
            hudless: Resource::NONE,
            flags: 0,
            only_generated: false,
            rect: [0; 4],
            frame: self.next.load(Relaxed),
        };
        let mut handle = self.handle;
        // SAFETY: a live context and its swap chain, serialized with Present.
        let result = unsafe { (api.configure)(&mut handle, &off.header) };
        let drained = wait_for_presents();
        if result == OK && drained.is_ok() {
            self.configured_onto.store(0, Relaxed);
            set_interface(None);
            return true;
        }
        PROXY_FAILED.store(true, Relaxed);
        tracing::error!(configure = result, drain = ?drained, "FSR frame generation: AMD pacing could not be stopped safely");
        false
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // The runtime may still hold our raw handle if detaching failed.
        if !self.pause_proxy() {
            return;
        }
        let Some(api) = ffx::api(self.library) else { return };
        // Every list of ours that named the context has run (as for NGX's
        // feature, `crate::dlssfg`). The SDK's shutdown configures the
        // context off first to flush its replacement swap chain's work,
        // which pause_proxy has already drained for a proxied context.
        // SAFETY: a context the runtime made.
        let result = unsafe { (api.destroy)(&mut self.handle, std::ptr::null()) };
        if result != OK {
            tracing::warn!(result, generator = self.library.name(), "frame generation: the context could not be destroyed");
        }
    }
}

/// What one generation is given.
pub(crate) struct Frame<'a> {
    /// The swap chain the pictures are shown on.
    pub swap_chain: *mut c_void,
    /// Our copies of the frame's depth and motion vectors, in the state of
    /// a shader's read outside the pixel stage.
    pub depth: &'a ID3D12Resource,
    pub vectors: &'a ID3D12Resource,
    /// The title's picture, in the same state; and the generated one's
    /// texture, in the state of unordered access. Each is left as it was.
    pub picture: &'a ID3D12Resource,
    pub output: Option<&'a ID3D12Resource>,
    /// The scene rectangle in the full input buffer.
    pub rect: [i32; 4],
    pub proxy: bool,
    pub format: DXGI_FORMAT,
    pub render: [u32; 2],
    /// As the title gives them to its upscaler: jitter in render pixels,
    /// the motion vectors' scale to pixels, the two plane distances in its
    /// order and the vertical field of view in radians.
    pub jitter: [f32; 2],
    pub vectors_scale: [f32; 2],
    pub planes: [f32; 2],
    pub fov: f32,
    pub frame_ms: f32,
    pub reset: bool,
    /// The camera in the world: its position and its unit axes.
    pub position: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
    pub forward: [f32; 3],
    /// The colour without the interface (`crate::hudless`), read by the
    /// configuration; none: the input stays empty.
    pub hudless: Option<&'a ID3D12Resource>,
}

impl Context {
    /// The runtime that made it.
    pub(crate) fn library(&self) -> ffx::Library {
        self.library
    }

    /// A context for pictures of `size` and `format`, from inputs of
    /// `render` at most, with creation `flags` ([`flags`]).
    pub(crate) fn make(
        library: ffx::Library,
        size: [u32; 2],
        format: DXGI_FORMAT,
        render: [u32; 2],
        flags: u32,
        proxy: bool,
    ) -> Result<Context, String> {
        let api = ffx::api(library).ok_or("no FidelityFX runtime")?;
        // One creation, with the chain made anew for it: the version of the headers, the
        // pinned version if any (`LARP_FSR_FG_VERSION`), the backend.
        let create = |pin: Option<u64>| -> Result<(u32, ffx::Context), String> {
            let mut backend = ffx::backend().ok_or("no host device")?;
            let mut over = OverrideVersion { header: Header { kind: ffx::OVERRIDE_VERSION, next: &mut backend.header }, id: pin.unwrap_or(0) };
            let after: *mut Header = if pin.is_some() { &mut over.header } else { &mut backend.header };
            let mut version = CreateVersion { header: Header { kind: ffx::CREATE_FRAMEGENERATION_VERSION, next: after }, version: HEADERS_VERSION };
            let mut desc = CreateDesc {
                header: Header { kind: ffx::CREATE_FRAMEGENERATION, next: &mut version.header },
                flags,
                display: size,
                max_render: render,
                format: ffx::surface_format(format),
            };
            let mut handle: ffx::Context = std::ptr::null_mut();
            // SAFETY: a chain of descriptions that live until the call returns;
            // no allocation callbacks.
            let result = unsafe { (api.create)(&mut handle, &mut desc.header, std::ptr::null()) };
            Ok((result, handle))
        };
        // AMD's runtime only: DittoSR's answers no version query.
        let pinned = if matches!(library, ffx::Library::Amd) { pinned_version(library, proxy) } else { None };
        let (mut result, mut handle) = create(pinned.as_ref().map(|(id, _)| *id))?;
        if !proxy && pinned.is_some() && (result != OK || handle.is_null()) {
            // The pin refused: the runtime's own pick, as without the switch.
            tracing::warn!(result, "FSR frame generation: the pinned version was refused; made with the newest instead");
            (result, handle) = create(None)?;
        }
        if result != OK || handle.is_null() {
            return Err(format!("the context could not be made (FidelityFX {result})"));
        }
        // (DittoSR's own context answers no version query.)
        let provider = ffx::provider(library, &mut handle).unwrap_or_else(|| match library {
            ffx::Library::Amd => "?".to_owned(),
            ffx::Library::Ditto => "DittoSR".to_owned(),
        });
        let mut usage = MemoryUsage::default();
        let mut query = MemoryQuery { header: Header::new(ffx::QUERY_FRAMEGENERATION_GPU_MEMORY_USAGE), usage: &mut usage };
        // SAFETY: a context the runtime made; it writes the usage.
        let memory = if unsafe { (api.query)(&mut handle, &mut query.header) } == OK { usage.total } else { 0 };
        Ok(Context { library, handle, configured_onto: AtomicUsize::new(0), next: AtomicU64::new(0), provider, memory })
    }

    /// Records the generation of the frame before `f`'s picture on `list`;
    /// Err: the call that failed and its code.
    pub(crate) fn generate(&self, list: &ID3D12GraphicsCommandList, f: &Frame) -> Result<(), String> {
        let api = ffx::api(self.library).ok_or("no FidelityFX runtime")?;
        let frame = self.next.fetch_add(1, Relaxed);
        let rect = f.rect;
        let mut handle = self.handle;
        let own_flags = if f.proxy { 0 } else { NO_SWAP_CHAIN };
        let configure = Configure {
            header: Header::new(ffx::CONFIGURE_FRAMEGENERATION),
            swap_chain: f.swap_chain,
            present_callback: if f.proxy { present_callback as *const c_void } else { std::ptr::null() },
            present_callback_context: std::ptr::null_mut(),
            generation_callback: if f.proxy { generation_callback as *const c_void } else { std::ptr::null() },
            generation_callback_context: if f.proxy { self.handle } else { std::ptr::null_mut() },
            enabled: true,
            allow_async: false,
            hudless: f.hudless.map_or(Resource::NONE, |t| ffx::resource(t, ffx::STATE_COMPUTE_READ)),
            flags: own_flags,
            only_generated: false,
            rect,
            frame,
        };
        // SAFETY: a context the runtime made and a description that lives
        // until the call returns.
        if f.proxy {
            self.configured_onto.store(f.swap_chain as usize, Relaxed);
        }
        let result = unsafe { (api.configure)(&mut handle, &configure.header) };
        if result != OK {
            return Err(format!("configuring returned FidelityFX {result}"));
        }
        let prepare = Prepare {
            header: Header::new(match self.library {
                ffx::Library::Amd => ffx::DISPATCH_FRAMEGENERATION_PREPARE_V2,
                // The first preparation's fields: the start of this one
                // (module comment).
                ffx::Library::Ditto => ffx::DISPATCH_FRAMEGENERATION_PREPARE,
            }),
            frame,
            flags: own_flags,
            list: list.as_raw(),
            render: f.render,
            jitter: f.jitter,
            vectors_scale: f.vectors_scale.map(|v| if v == 0.0 { 1.0 } else { v }),
            frame_ms: f.frame_ms,
            reset: f.reset,
            near: f.planes[0],
            far: f.planes[1],
            fov: f.fov,
            // As AMD's sample: the runtime's own unit.
            meters: 0.0,
            depth: ffx::resource(f.depth, ffx::STATE_COMPUTE_READ),
            vectors: ffx::resource(f.vectors, ffx::STATE_COMPUTE_READ),
            position: f.position,
            up: f.up,
            right: f.right,
            forward: f.forward,
        };
        // SAFETY: as above; an open list of ours and live textures.
        let result = unsafe { (api.dispatch)(&mut handle, &prepare.header) };
        if result != OK {
            return Err(format!("the preparation returned FidelityFX {result}"));
        }
        if f.proxy {
            return Ok(());
        }
        let output = f.output.ok_or("no output texture for manual frame generation")?;
        let mut outputs = [Resource::NONE; 4];
        outputs[0] = ffx::resource(output, ffx::STATE_UNORDERED_ACCESS);
        let hdr = hdr(f.format);
        let generate = Generate {
            header: Header::new(ffx::DISPATCH_FRAMEGENERATION),
            list: list.as_raw(),
            picture: ffx::resource(f.picture, ffx::STATE_COMPUTE_READ),
            outputs,
            count: 1,
            reset: f.reset,
            // scRGB's 1.0 is 80 nits: a range of 0 to 80 leaves its values
            // as they are in the runtime's linear colour.
            transfer: if hdr { TRANSFER_SCRGB } else { TRANSFER_SRGB },
            luminance: if hdr { [0.0, 80.0] } else { [0.0, 0.0] },
            rect,
            frame,
        };
        // SAFETY: as above.
        let result = unsafe { (api.dispatch)(&mut handle, &generate.header) };
        if result != OK {
            return Err(format!("the generation returned FidelityFX {result}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_uses_composited_4k_buffer_for_1440p_scene() {
        let picture = [2560, 1440];
        let back_buffer = [3840, 2160];
        assert_eq!(frame_geometry(picture, Some(back_buffer), None), (back_buffer, [0, 0, 3840, 2160]));
        assert_eq!(frame_geometry(picture, None, None), (picture, [0, 0, 2560, 1440]));
    }

    #[test]
    fn proxy_rect_excludes_bars_from_the_composited_buffer() {
        let viewport = D3D12_VIEWPORT {
            TopLeftX: 491.5,
            TopLeftY: 0.0,
            Width: 2857.0,
            Height: 2160.0,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        assert_eq!(
            frame_geometry([2560, 1440], Some([3840, 2160]), Some(viewport)),
            ([3840, 2160], [492, 0, 2857, 2160])
        );
    }
}
