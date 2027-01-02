//! Connection, Wi-Fi networks, Bluetooth.
use crate::Post;
use smooth_core::i18n::tr;
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use windows::core::*;
use windows::Devices::Bluetooth::*;
use windows::Devices::Enumeration::*;
use windows::Devices::Radios::*;
use windows::Networking::Connectivity::*;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::WiFi::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wifi {
    pub ssid: String,
    /// 0–100.
    pub signal: u32,
    pub secure: bool,
    pub known: bool,
    pub connected: bool,
    /// What Windows calls it; not always the name of the network.
    pub profile: String,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Bluetooth {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub battery: Option<u8>,
    pub container: Option<GUID>,
    pub audio: bool,
    pub output: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Net {
    pub online: bool,
    /// Name of the connection; the network's name on Wi-Fi.
    pub name: String,
    pub wireless: bool,
    /// 0–4.
    pub bars: u8,
    /// `None`: this computer has no such radio.
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub networks: Vec<Wifi>,
    /// Windows wants the location permission before it lists networks.
    pub blocked: bool,
    /// The network that could not be joined last time.
    pub failed: Option<String>,
    pub devices: Vec<Bluetooth>,
    pub bt_pending: Option<(String, bool)>,
    pub bt_error: Option<String>,
}
#[derive(Clone, Debug)]
pub enum Cmd {
    Refresh,
    /// Look around for wireless networks.
    Scan,
    WifiPower(bool),
    BluetoothPower(bool),
    ScanBt,
    /// Explicit refresh clears a previous link failure.
    ResetBt,
    BluetoothLink(String, bool),
    LinkFinished(u64, bool),
    Connect(String, Option<String>),
    /// See whether joining this network has worked; so many looks are left.
    Check(String, u8),
    Disconnect,
}

fn radio(kind: RadioKind) -> Option<Radio> {
    Radio::GetRadiosAsync().ok()?.join().ok()?.into_iter().find(|r| r.Kind().is_ok_and(|k| k == kind))
}
fn power(kind: RadioKind, on: bool) {
    let _ = Radio::RequestAccessAsync().and_then(|a| a.join());
    if let Some(r) = radio(kind) {
        let _ = r.SetStateAsync(if on { RadioState::On } else { RadioState::Off }).and_then(|a| a.join());
    }
}

fn status(n: &mut Net) {
    (n.online, n.name, n.wireless, n.bars) = (false, String::new(), false, 0);
    let Ok(p) = NetworkInformation::GetInternetConnectionProfile() else { return };
    n.online = p.GetNetworkConnectivityLevel().is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
    n.wireless = p.IsWlanConnectionProfile().unwrap_or(false);
    n.name = p.ProfileName().map(|s| s.to_string()).unwrap_or_default();
    n.bars = p.GetSignalBars().and_then(|b| b.Value()).unwrap_or(4).min(4);
}

struct Wlan {
    handle: HANDLE,
    interface: GUID,
}
impl Wlan {
    fn open() -> Option<Wlan> {
        unsafe {
            let (mut v, mut h) = (0, HANDLE::default());
            if WlanOpenHandle(2, None, &mut v, &mut h) != 0 {
                return None;
            }
            let mut l = std::ptr::null_mut();
            let mut w = Wlan { handle: h, interface: GUID::zeroed() };
            if WlanEnumInterfaces(h, None, &mut l) != 0 || l.is_null() {
                return None;
            }
            let found = (*l).dwNumberOfItems > 0;
            if found {
                w.interface = (*l).InterfaceInfo[0].InterfaceGuid;
            }
            WlanFreeMemory(l as _);
            found.then_some(w)
        }
    }
    fn list(&self) -> std::result::Result<Vec<Wifi>, u32> {
        unsafe {
            let mut l = std::ptr::null_mut();
            let r = WlanGetAvailableNetworkList(self.handle, &self.interface, 0, None, &mut l);
            if r != 0 || l.is_null() {
                return Err(r);
            }
            let mut out: Vec<Wifi> = vec![];
            for n in std::slice::from_raw_parts((*l).Network.as_ptr(), (*l).dwNumberOfItems as usize) {
                let s = &n.dot11Ssid;
                let ssid = String::from_utf8_lossy(&s.ucSSID[..(s.uSSIDLength as usize).min(32)]).into_owned();
                if ssid.is_empty() {
                    continue;
                }
                let w = Wifi {
                    ssid,
                    signal: n.wlanSignalQuality,
                    secure: n.bSecurityEnabled.as_bool(),
                    known: n.dwFlags & 2 != 0,
                    connected: n.dwFlags & 1 != 0,
                    profile: crate::util::text(&n.strProfileName),
                };
                match out.iter_mut().find(|o| o.ssid == w.ssid) {
                    Some(o) => {
                        o.signal = o.signal.max(w.signal);
                        o.known |= w.known;
                        // Two different ones can have the same name. Better to ask for a password in vain.
                        o.secure |= w.secure;
                        if o.profile.is_empty() {
                            o.profile = w.profile;
                        }
                        o.connected |= w.connected;
                    }
                    None => out.push(w),
                }
            }
            WlanFreeMemory(l as _);
            out.sort_by_key(|w| (!w.connected, !w.known, std::cmp::Reverse(w.signal)));
            Ok(out)
        }
    }
    /// `true` when a new password is being tried.
    fn connect(&self, ssid: &str, password: Option<&str>) -> bool {
        let list = self.list().unwrap_or_default();
        // Gone since the list was shown.
        let Some(w) = list.iter().find(|w| w.ssid == ssid) else { return false };
        let save = |xml: String, replace: bool| unsafe {
            let mut why = 0;
            WlanSetProfile(self.handle, &self.interface, 0, &HSTRING::from(xml), None, replace, None, &mut why);
        };
        let name = match password {
            Some(p) => {
                save(profile(ssid, p), true);
                ssid
            }
            None if w.known => &w.profile,
            None if !w.secure => {
                save(profile(ssid, ""), false);
                ssid
            }
            None => return false,
        };
        let name = HSTRING::from(name);
        let c = WLAN_CONNECTION_PARAMETERS { wlanConnectionMode: wlan_connection_mode_profile, strProfile: PCWSTR(name.as_ptr()), dot11BssType: dot11_BSS_type_any, ..Default::default() };
        unsafe { WlanConnect(self.handle, &self.interface, &c, None) };
        password.is_some()
    }
    fn forget(&self, profile: &str) {
        unsafe {
            WlanDeleteProfile(self.handle, &self.interface, &HSTRING::from(profile), None);
        }
    }
}
impl Drop for Wlan {
    fn drop(&mut self) {
        unsafe {
            WlanCloseHandle(self.handle, None);
        }
    }
}
fn profile(ssid: &str, password: &str) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let security = if password.is_empty() {
        "<authEncryption><authentication>open</authentication><encryption>none</encryption><useOneX>false</useOneX></authEncryption>".to_string()
    } else {
        format!("<authEncryption><authentication>WPA2PSK</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption><sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>", esc(password))
    };
    // Anybody can put up an open network with the same name, so those are never joined unasked.
    let mode = if password.is_empty() { "manual" } else { "auto" };
    let s = esc(ssid);
    format!("<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\"><name>{s}</name><SSIDConfig><SSID><name>{s}</name></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>{mode}</connectionMode><MSM><security>{security}</security></MSM></WLANProfile>")
}

// Resolve only the selected endpoint. Never remove pairing or toggle the radio.
fn disconnect_bt(id: &str) -> Result<bool> {
    use windows::Win32::System::IO::DeviceIoControl;
    #[link(name = "bluetoothapis", kind = "raw-dylib")]
    unsafe extern "system" {
        fn BluetoothFindFirstRadio(params: *const u32, radio: *mut HANDLE) -> HANDLE;
        fn BluetoothFindNextRadio(search: HANDLE, radio: *mut HANDLE) -> BOOL;
        fn BluetoothFindRadioClose(search: HANDLE) -> BOOL;
    }
    const IOCTL_BTH_DISCONNECT_DEVICE: u32 = 0x0041000c;
    if id.is_empty() { return Ok(false); }
    let key = HSTRING::from(id);
    let addr = BluetoothDevice::FromIdAsync(&key).and_then(|op| op.join()).and_then(|d| d.BluetoothAddress())
        .or_else(|_| BluetoothLEDevice::FromIdAsync(&key)?.join()?.BluetoothAddress())?;
    if addr == 0 || addr > 0xffffffffffff { return Ok(false); }
    unsafe {
        let mut radio = HANDLE::default();
        let search = BluetoothFindFirstRadio(&4u32, &mut radio);
        if search.is_invalid() { return Ok(false); }
        let ok = loop {
            let mut count = 0u32;
            let sent = DeviceIoControl(radio, IOCTL_BTH_DISCONNECT_DEVICE, Some((&addr as *const u64).cast()),
                8, None, 0, Some(&mut count), None).is_ok();
            let _ = CloseHandle(radio);
            if sent || !BluetoothFindNextRadio(search, &mut radio).as_bool() { break sent; }
        };
        let _ = BluetoothFindRadioClose(search);
        Ok(ok)
    }
}
fn paired() -> Vec<Bluetooth> {
    const CONTAINER: &HSTRING = h!("System.Devices.Aep.ContainerId");
    const CONNECTED: &HSTRING = h!("System.Devices.Aep.IsConnected");
    const BATTERY: &HSTRING = h!("{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2");
    let ask = |selector: Result<HSTRING>| -> Result<Vec<Bluetooth>> {
        let props: windows_collections::IIterable<HSTRING> = vec![CONNECTED.clone(), CONTAINER.clone()].into();
        let all = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&selector?, &props)?.join()?;
        Ok(all
            .into_iter()
            .filter_map(|d| {
                let on = d.Properties().ok()?.Lookup(CONNECTED).ok().and_then(|v| v.cast::<windows::Foundation::IReference<bool>>().ok()?.Value().ok()).unwrap_or(false);
                let container = d.Properties().ok()?.Lookup(CONTAINER).ok()
                    .and_then(|v| v.cast::<windows::Foundation::IReference<GUID>>().ok()?.Value().ok())
                    .filter(|g| *g != GUID::zeroed());
                Some(Bluetooth { id: d.Id().ok()?.to_string(), name: d.Name().ok()?.to_string(), connected: on, container, ..Default::default() })
            })
            .collect())
    };
    let mut out = ask(BluetoothDevice::GetDeviceSelectorFromPairingState(true)).unwrap_or_default();
    for d in ask(BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)).unwrap_or_default() {
        match out.iter_mut().find(|o| o.container.is_some() && o.container == d.container) {
            Some(o) => o.connected |= d.connected,
            None => out.push(d),
        }
    }
    let routes = crate::audio::routes().unwrap_or_default();
    for d in &mut out {
        if let Some(r) = routes.iter().find(|r| Some(r.container) == d.container) {
            d.audio = true;
            d.connected = r.active;
            d.output = r.active.then(|| r.id.clone());
        }
    }
    // Battery levels hang on a driver-level device with a similar name.
    if out.iter().any(|d| d.connected) {
        let levels = || -> Result<Vec<(String, u8)>> {
            let props: windows_collections::IIterable<HSTRING> = vec![BATTERY.clone()].into();
            let all = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(h!("System.Devices.DeviceInstanceId:~<\"BTH\""), &props, DeviceInformationKind::Device)?.join()?;
            Ok(all
                .into_iter()
                .filter_map(|d| {
                    let v = d.Properties().ok()?.Lookup(BATTERY).ok()?.cast::<windows::Foundation::IReference<u8>>().ok()?.Value().ok()?;
                    Some((d.Name().ok()?.to_string(), v))
                })
                .collect())
        };
        for (name, v) in levels().unwrap_or_default() {
            if let Some(d) = out.iter_mut().find(|d| d.connected && name.starts_with(&d.name)) {
                d.battery = Some(v.min(100));
            }
        }
    }
    out.retain(|d| !d.name.is_empty());
    out.sort_by_key(|d| (!d.connected, d.name.to_lowercase()));
    out
}

fn audio_link(device: &Bluetooth, connect: bool) -> bool {
    let Some(container) = device.container else { return false };
    let Ok(routes) = crate::audio::routes() else { return false };
    let mut sent = false;
    for route in routes.iter().filter(|r| r.container == container) {
        if crate::audio::bluetooth_request(route, connect).is_ok() {
            sent = true;
            if connect {
                break;
            }
        }
    }
    sent
}

fn change_link(device: Bluetooth, connect: bool) -> bool {
    let sent = if device.audio {
        audio_link(&device, connect)
    } else {
        !connect && disconnect_bt(&device.id).unwrap_or(false)
    };
    if !sent {
        return false;
    }
    for _ in 0..16 {
        std::thread::sleep(Duration::from_millis(500));
        if device.audio {
            if let Ok(routes) = crate::audio::routes() {
                let mut same = routes.iter().filter(|r| Some(r.container) == device.container).peekable();
                if same.peek().is_some() && same.any(|r| r.active) == connect {
                    return true;
                }
            }
        } else if paired().iter().any(|d| d.id == device.id && d.connected == connect) {
            return true;
        }
    }
    false
}

pub fn start(post: Post<Net>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("network", move || {
        let send = own.clone();
        let _ = NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(move |_| {
            let _ = send.send(Cmd::Refresh);
            Ok(())
        }));
        for kind in [RadioKind::WiFi, RadioKind::Bluetooth] {
            if let Some(r) = radio(kind) {
                let send = own.clone();
                let _ = r.StateChanged(&windows::Foundation::TypedEventHandler::new(move |_, _| {
                    let _ = send.send(Cmd::Refresh);
                    Ok(())
                }));
                // Keep it: the event dies with the object.
                std::mem::forget(r);
            }
        }
        let mut net = Net::default();
        let mut request = 0u64;
        let mut last = None;
        let mut cmd = Cmd::Refresh;
        loop {
            let scan = matches!(cmd, Cmd::Scan);
            let scan_bt = matches!(cmd, Cmd::ScanBt | Cmd::ResetBt | Cmd::BluetoothPower(_))
                || matches!(cmd, Cmd::LinkFinished(n, _) if n == request && net.bt_pending.is_some());
            match cmd {
                Cmd::BluetoothLink(id, connect) if net.bt_pending.is_none() => {
                    net.bt_error = None;
                    if let Some(d) = net.devices.iter().find(|d| d.id == id && d.connected != connect && (!connect || d.audio)).cloned() {
                        request = request.wrapping_add(1);
                        net.bt_pending = Some((id, connect));
                        let send = own.clone();
                        crate::util::thread("bluetooth link", move || {
                            let _ = send.send(Cmd::LinkFinished(request, change_link(d, connect)));
                        });
                        later(&own, 15000, Cmd::LinkFinished(request, false));
                    } else {
                        net.bt_error = Some(tr("Device state changed, refresh and try again").into());
                    }
                }
                Cmd::LinkFinished(n, ok) if n == request => {
                    if let Some((_, connect)) = net.bt_pending.take() {
                        if !ok {
                            net.bt_error = Some(if connect {
                                tr("Turn on the headset or retry in Windows")
                            } else {
                                tr("Disconnection unconfirmed, refresh or retry in Windows")
                            }.into());
                        }
                    }
                }
                Cmd::ResetBt => net.bt_error = None,
                Cmd::WifiPower(on) => power(RadioKind::WiFi, on),
                Cmd::BluetoothPower(on) => power(RadioKind::Bluetooth, on),
                Cmd::Connect(ssid, pw) => {
                    net.failed = None;
                    if Wlan::open().is_some_and(|w| w.connect(&ssid, pw.as_deref())) {
                        later(&own, 1500, Cmd::Check(ssid, 10));
                    }
                    later(&own, 2500, Cmd::Scan);
                }
                Cmd::Check(ssid, left) => {
                    if let Some(w) = Wlan::open() {
                        let on = w.list().is_ok_and(|l| l.iter().any(|w| w.ssid == ssid && w.connected));
                        if on {
                            later(&own, 0, Cmd::Scan);
                        } else if left > 0 {
                            later(&own, 1500, Cmd::Check(ssid, left - 1));
                        } else {
                            // A wrong password must not stay, or nobody would be asked for the right one.
                            w.forget(&ssid);
                            net.failed = Some(ssid);
                            later(&own, 0, Cmd::Scan);
                        }
                    }
                }
                Cmd::Disconnect => unsafe {
                    if let Some(w) = Wlan::open() {
                        WlanDisconnect(w.handle, &w.interface, None);
                    }
                },
                _ => {}
            }
            status(&mut net);
            let on = |k| radio(k).map(|r| r.State().is_ok_and(|s| s == RadioState::On));
            (net.wifi, net.bluetooth) = (on(RadioKind::WiFi), on(RadioKind::Bluetooth));
            if scan {
                if let Some(w) = Wlan::open() {
                    unsafe { WlanScan(w.handle, &w.interface, None, None, None) };
                    match w.list() {
                        Ok(l) => (net.networks, net.blocked) = (l, false),
                        Err(e) => net.blocked = e == ERROR_ACCESS_DENIED.0,
                    }
                }
            }
            if net.bluetooth != Some(true) {
                net.devices.clear();
                net.bt_pending = None;
                net.bt_error = None;
            } else if scan_bt || last.as_ref().is_some_and(|n: &Net| n.bluetooth != net.bluetooth) {
                net.devices = paired();
            }
            if last.as_ref() != Some(&net) {
                last = Some(net.clone());
                post(net.clone());
            }
            cmd = match rx.recv() {
                Ok(c) => c,
                Err(_) => break,
            };
        }
    });
    tx
}
fn later(tx: &Sender<Cmd>, ms: u64, c: Cmd) {
    let tx = tx.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms));
        let _ = tx.send(c);
    });
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "read-only Windows Bluetooth inventory"]
    fn paired_audio_inventory() {
        unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED).ok().unwrap() };
        let routes = crate::audio::routes().unwrap();
        println!("{} render routes", routes.len());
        for d in super::paired() {
            let filters: Vec<_> = routes.iter().filter(|r| Some(r.container) == d.container).map(crate::audio::check_filter).collect();
            println!("{}: container={} audio={} active={} filters={filters:?}", d.name, d.container.is_some(), d.audio, d.connected);
        }
    }
    #[test]
    fn names_cannot_break_the_profile() {
        let p = super::profile("a<b>&\"c", "p&<w");
        assert!(p.contains("<name>a&lt;b&gt;&amp;&quot;c</name>") && p.contains("<keyMaterial>p&amp;&lt;w</keyMaterial>"));
        let open = super::profile("open", "");
        assert!(!open.contains("sharedKey") && open.contains(">manual<") && p.contains(">auto<"));
    }
}
