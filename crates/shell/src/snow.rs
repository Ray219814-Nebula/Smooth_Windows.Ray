//! Optional snow scene. Only attach to the Windows 11 split desktop hierarchy.
use smooth_platform::{image, util};
use std::{
    fs, thread,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
        System::{Com::*, Power::*, Registry::HKEY_CURRENT_USER},
        UI::WindowsAndMessaging::*,
    },
    core::*,
};

static ENABLED: AtomicBool = AtomicBool::new(false);
static PLAYING: AtomicBool = AtomicBool::new(false);

pub fn enable(on: bool) {
    ENABLED.store(on, Ordering::Release);
}

pub fn playing() -> bool {
    PLAYING.load(Ordering::Acquire)
}

pub fn original() -> Option<String> {
    picture("snow-scene.txt")
}

pub fn winter() -> Option<String> {
    picture("winter-armor.txt")
}

fn picture(file: &str) -> Option<String> {
    let selected = fs::read_to_string(util::data_dir().join(file)).ok()?;
    let path = selected.trim();
    std::path::Path::new(path).is_file().then(|| path.to_owned())
}

fn scene() -> Option<(String, bool)> {
    if !ENABLED.load(Ordering::Acquire) {
        return None;
    }
    let path = util::reg_text(HKEY_CURRENT_USER, r"Control Panel\Desktop", "WallPaper")?;
    let armor = winter().is_some_and(|s| path.eq_ignore_ascii_case(&s));
    if !armor && !original().is_some_and(|s| path.eq_ignore_ascii_case(&s)) {
        return None;
    }
    // A stale registry value must never let this opaque layer cover a different picture.
    match smooth_platform::wallpaper::current(0, 0) {
        smooth_platform::wallpaper::Picture::File(f) if f.eq_ignore_ascii_case(&path) => Some((path, armor)),
        _ => None,
    }
}

pub fn start(on: bool) {
    enable(on);
    let _ = thread::Builder::new().name("snow".into()).spawn(|| unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        loop {
            if let Some((path, armor)) = scene() {
                if let Err(e) = play(&path, armor) {
                    let _ = fs::write(util::data_dir().join("snow-error.log"), e.to_string());
                }
            }
            PLAYING.store(false, Ordering::Release);
            thread::sleep(Duration::from_secs(1));
        }
    });
}

#[link(name = "d3dcompiler_47", kind = "raw-dylib")]
unsafe extern "system" {
    fn D3DCompile(
        data: *const u8,
        size: usize,
        name: usize,
        defs: usize,
        include: usize,
        entry: *const i8,
        target: *const i8,
        flags: u32,
        extra: u32,
        code: *mut *mut std::ffi::c_void,
        error: *mut *mut std::ffi::c_void,
    ) -> HRESULT;
}
unsafe fn compile(entry: &std::ffi::CStr, target: &std::ffi::CStr) -> Result<Vec<u8>> {
    unsafe {
        let src = include_bytes!("snow.hlsl");
        let mut blob = std::ptr::null_mut();
        let mut err = std::ptr::null_mut();
        let status = D3DCompile(src.as_ptr(), src.len(), 0, 0, 0, entry.as_ptr(), target.as_ptr(), 0, 0, &mut blob, &mut err);
        let bytes = |ptr| {
            let b = ID3DBlob::from_raw(ptr);
            std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize()).to_vec()
        };
        if !err.is_null() {
            let msg = bytes(err);
            if status.is_err() {
                return Err(Error::new(status, String::from_utf8_lossy(&msg)));
            }
        }
        status.ok()?;
        Ok(bytes(blob))
    }
}
struct Layer(HWND);
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

unsafe fn play(path: &str, armor: bool) -> Result<()> {
    unsafe {
        let parent = FindWindowW(w!("Progman"), None)?;
        let icons = FindWindowExW(Some(parent), None, w!("SHELLDLL_DefView"), None)?;
        let _worker = FindWindowExW(Some(parent), Some(icons), w!("WorkerW"), None)?;
        let mut bounds = RECT::default();
        GetClientRect(parent, &mut bounds)?;
        let (width, height) = (bounds.right, bounds.bottom);
        if width <= 0 || height <= 0 || GetSystemMetrics(SM_CMONITORS) != 1 {
            return Ok(());
        }
        let img = image::load(path, 4096)?;
        let layer = Layer(CreateWindowExW(WS_EX_NOACTIVATE, w!("STATIC"), w!("SmoothSnow"), WS_CHILD | WS_CLIPSIBLINGS | WINDOW_STYLE(13), 0, 0, width, height, Some(parent), None, None, None)?);
        let mut device = None;
        let mut context = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context))?;
        let dev = device.unwrap();
        let ctx = context.unwrap();
        let dx: IDXGIDevice = dev.cast()?;
        let factory: IDXGIFactory2 = dx.GetAdapter()?.GetParent()?;
        let sample = DXGI_SAMPLE_DESC { Count: 1, Quality: 0 };
        let format = DXGI_FORMAT_B8G8R8A8_UNORM;
        let chain = factory.CreateSwapChainForHwnd(
            &dev,
            layer.0,
            &DXGI_SWAP_CHAIN_DESC1 {
                Width: width as u32,
                Height: height as u32,
                Format: format,
                SampleDesc: sample,
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                ..Default::default()
            },
            None,
            None,
        )?;
        let back: ID3D11Texture2D = chain.GetBuffer(0)?;
        let mut target = None;
        dev.CreateRenderTargetView(&back, None, Some(&mut target))?;
        let mut tex = None;
        dev.CreateTexture2D(
            &D3D11_TEXTURE2D_DESC { Width: img.w, Height: img.h, MipLevels: 1, ArraySize: 1, Format: format, SampleDesc: sample, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, ..Default::default() },
            Some(&D3D11_SUBRESOURCE_DATA { pSysMem: img.bgra.as_ptr().cast(), SysMemPitch: img.w * 4, ..Default::default() }),
            Some(&mut tex),
        )?;
        let mut srv = None;
        dev.CreateShaderResourceView(&tex.unwrap(), None, Some(&mut srv))?;
        drop(img);
        let mut sampler = None;
        dev.CreateSamplerState(
            &D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                MaxAnisotropy: 1,
                ..Default::default()
            },
            Some(&mut sampler),
        )?;
        let (mut vs, mut ps, mut buf) = (None, None, None);
        dev.CreateVertexShader(&compile(c"vs", c"vs_5_0")?, None, Some(&mut vs))?;
        dev.CreatePixelShader(&compile(if armor { c"winter" } else { c"ps" }, c"ps_5_0")?, None, Some(&mut ps))?;
        dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: 144, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut buf))?;
        ctx.VSSetShader(vs.as_ref(), None);
        ctx.PSSetShader(ps.as_ref(), None);
        ctx.PSSetShaderResources(0, Some(&[srv]));
        ctx.PSSetSamplers(0, Some(&[sampler]));
        ctx.PSSetConstantBuffers(0, Some(std::slice::from_ref(&buf)));
        ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1., ..Default::default() }]));
        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        let mut time = 0f32;
        let mut hair = Hair::default();
        let mut check = Instant::now();
        let mut power = SYSTEM_POWER_STATUS::default();
        let mut first = true;
        loop {
            let now = Instant::now();
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if !ENABLED.load(Ordering::Acquire) || !IsWindow(Some(layer.0)).as_bool() {
                break;
            }
            if now >= check {
                let mut size = RECT::default();
                GetClientRect(parent, &mut size)?;
                if size != bounds || !scene().is_some_and(|(file, kind)| file == path && kind == armor) || GetSystemMetrics(SM_CMONITORS) != 1 {
                    break;
                }
                let _ = GetSystemPowerStatus(&mut power);
                check = now + Duration::from_millis(900);
            }
            let fg = GetForegroundWindow();
            let mut rect = RECT::default();
            let mut pid = 0;
            GetWindowThreadProcessId(fg, Some(&mut pid));
            if !first
                && fg != parent
                && pid != std::process::id()
                && GetWindowRect(fg, &mut rect).is_ok()
                && (IsZoomed(fg).as_bool() || (rect.left <= 0 && rect.top <= 0 && rect.right >= width && rect.bottom >= height))
            {
                thread::sleep(Duration::from_millis(180));
                continue;
            }
            let [a, b, c, d, e, f, g, k] = hair.bend;
            let mut data = [0.0f32; 36];
            data[..12].copy_from_slice(&[time, width as f32, height as f32, 0., a, b, c, d, e, f, g, k]);
            hair.curls[0].offsets(7.0, &mut data[12..20]);
            hair.curls[1].offsets(6.0, &mut data[20..28]);
            hair.curls[2].offsets(8.0, &mut data[28..36]);
            ctx.UpdateSubresource(buf.as_ref().unwrap(), 0, None, data.as_ptr().cast(), 0, 0);
            ctx.OMSetRenderTargets(Some(std::slice::from_ref(&target)), None);
            ctx.Draw(3, 0);
            chain.Present(1, DXGI_PRESENT(0)).ok()?;
            if first {
                SetWindowPos(layer.0, Some(icons), 0, 0, width, height, SWP_SHOWWINDOW | SWP_NOACTIVATE)?;
                PLAYING.store(true, Ordering::Release);
                first = false;
            }
            let interval = Duration::from_micros(if power.ACLineStatus == 1 { 33333 } else { 66667 });
            thread::sleep(interval.saturating_sub(now.elapsed()));
            let dt = now.elapsed().as_secs_f32().min(0.1);
            if !armor {
                hair.advance(time, dt);
            }
            time += dt;
        }
        Ok(())
    }
}

// Two damped stages per lock. The tip follows the bend with its own
// momentum. Substeps keep the response consistent at 15 and 30 fps.
#[derive(Default)]
struct Hair {
    curls: [Curl; 3],
    bend: [f32; 8],
    velocity: [f32; 8],
}

impl Hair {
    fn advance(&mut self, time: f32, dt: f32) {
        let steps = (dt * 120.0).ceil().max(1.0) as usize;
        let h = dt / steps as f32;
        for step in 0..steps {
            let t = time + h * step as f32;
            let wind = 0.60 * (1.8*t + 0.45*(0.71*t).sin()).sin()
                + 0.27 * (3.35*t).sin() + 0.13 * (5.24*t).sin();
            let [left, tip, right, _, _, _, _, _] = self.bend;
            // The outer highlight catches gusts first. The tucked strands trail the tip.
            let breeze = wind - tip + 0.22 * (6.1 * t).sin();
            self.curls[0].step(h, 0.08 * left, 0.86 * wind + 0.65 * breeze, 10.5);
            self.curls[1].step(h, 0.15 * self.bend[4], wind - left + 0.3 * wind, 13.0);
            self.curls[2].step(h, 0.12 * self.bend[5], breeze - 0.19 * wind, 9.0);
            let targets = [
                wind, left, 0.91*wind + 0.09*(4.2*t).sin(), right,
                0.82*wind + 0.18*(5.1*t).sin(),
                0.68*left + 0.32*tip,
                0.78*tip + 0.12*(3.7*t).sin(),
                0.72*wind + 0.19*(4.6*t + 1.3).sin(),
            ];
            for (i, frequency) in [10.0, 5.6, 12.0, 6.8, 8.6, 4.4, 6.2, 5.1].into_iter().enumerate() {
                let spring = frequency * frequency * (targets[i] - self.bend[i]);
                let drag = frequency * (if i % 2 == 0 { 1.45 } else { 0.94 });
                self.velocity[i] += h * (spring - drag * self.velocity[i]);
                self.bend[i] += h * self.velocity[i];
            }
        }
    }
}

// Four fixed-length links below a moving attachment. Angles are measured
// from the painted tangent. Only the attachment is prescribed.
#[derive(Default)]
struct Curl {
    angle: [f32; 4],
    speed: [f32; 4],
}

impl Curl {
    fn step(&mut self, h: f32, drive: f32, gust: f32, stiffness: f32) {
        let old = self.angle;
        for i in 0..4 {
            let parent = if i == 0 { drive } else { old[i - 1] };
            // No return spring to a fixed point beyond the last link.
            let reaction = if i == 3 { 0.0 } else { 0.24 * (old[i + 1] - old[i]) };
            let omega = stiffness * (1.0 - 0.12 * i as f32);
            let torque = parent - old[i] + reaction + gust * [0.01, 0.045, 0.13, 0.26][i];
            self.speed[i] += h * (omega * omega * torque - 1.18 * omega * self.speed[i]);
            self.angle[i] += h * self.speed[i];
        }
    }

    fn offsets(&self, link: f32, out: &mut [f32]) {
        let (mut across, mut lift) = (0.0, 0.0);
        for (pair, angle) in out.chunks_exact_mut(2).zip(self.angle) {
            let (s, c) = angle.sin_cos();
            across += link * s;
            lift += link * (1.0 - c);
            pair.copy_from_slice(&[across, lift]);
        }
    }
}
#[cfg(test)]
#[test]
fn snow_shaders_compile() {
    unsafe {
        for entry in [c"ps", c"winter"] {
            assert!(!compile(entry, c"ps_5_0").unwrap().is_empty());
        }
    }
}
