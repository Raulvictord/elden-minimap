//! Entrada de mouse e controle para o menu de opções.
//!
//! O Elden Ring não lê teclado/mouse pelas mensagens da janela: ele usa DirectInput
//! (`dinput8.dll`), lê o controle por XInput (`xinput1_4.dll`) e fica recentralizando e
//! prendendo o cursor (`SetCursorPos`, `ClipCursor`). Por isso, com o menu aberto:
//!
//! - `SetCursorPos` vira no-op e `ClipCursor` solta o cursor;
//! - `IDirectInputDevice8::GetDeviceState/GetDeviceData` entregam zero ao jogo, e o
//!   movimento/cliques do mouse que o jogo ia receber são repassados ao ImGui;
//! - `XInputGetState` entrega o controle "parado" ao jogo, e nós lemos o estado real
//!   para navegar no menu.
//!
//! Com o menu fechado, todos os ganchos só repassam a chamada original.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use hudhook::mh::{MH_ApplyQueued, MH_Initialize, MhHook};
use hudhook::windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use hudhook::windows::core::{PCSTR, s, w};

use crate::log;

/// Quando true, o jogo não recebe teclado, mouse nem controle.
static SUPPRESS: AtomicBool = AtomicBool::new(false);

pub fn set_suppressed(value: bool) {
    let previous = SUPPRESS.swap(value, Ordering::SeqCst);
    if previous && !value {
        restore_clip();
    } else if !previous && value {
        free_clip();
    }
}

fn suppressed() -> bool {
    SUPPRESS.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------------------------------
// Mouse vindo do DirectInput
// ---------------------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
pub struct MouseInput {
    pub dx: f32,
    pub dy: f32,
    pub wheel: f32,
    pub buttons: [bool; 3],
    /// O jogo leu o mouse pelo DirectInput desde a última coleta.
    pub seen: bool,
}

static MOUSE: Mutex<MouseInput> = Mutex::new(MouseInput {
    dx: 0.0,
    dy: 0.0,
    wheel: 0.0,
    buttons: [false; 3],
    seen: false,
});

/// Pega (e zera) o movimento acumulado; os botões mantêm o último estado.
pub fn take_mouse() -> MouseInput {
    let mut mouse = MOUSE.lock().unwrap();
    let taken = *mouse;
    mouse.dx = 0.0;
    mouse.dy = 0.0;
    mouse.wheel = 0.0;
    mouse.seen = false;
    taken
}

// Layouts do DirectInput (dinput.h).
const DEVTYPE_MOUSE: u8 = 0x12;
/// DI8DEVTYPE_JOYSTICK (0x14), GAMEPAD (0x15) e DRIVING (0x16).
const DEVTYPE_JOYSTICK: u8 = 0x14;
const DEVTYPE_DRIVING: u8 = 0x16;
const DIMOFS_X: u32 = 0;
const DIMOFS_Y: u32 = 4;
const DIMOFS_Z: u32 = 8;
const DIMOFS_BUTTON0: u32 = 12;

#[repr(C)]
struct DiDevCaps {
    size: u32,
    flags: u32,
    dev_type: u32,
    rest: [u32; 8],
}

#[repr(C)]
struct DiDeviceObjectData {
    ofs: u32,
    data: u32,
    timestamp: u32,
    sequence: u32,
    app_data: usize,
}

type GetCapabilitiesFn = unsafe extern "system" fn(*mut c_void, *mut DiDevCaps) -> i32;
type GetDeviceStateFn = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> i32;
type GetDeviceDataFn =
    unsafe extern "system" fn(*mut c_void, u32, *mut DiDeviceObjectData, *mut u32, u32) -> i32;
type SetCooperativeLevelFn = unsafe extern "system" fn(*mut c_void, *mut c_void, u32) -> i32;

// Índices na vtable de IDirectInputDevice8.
const VT_GET_CAPABILITIES: usize = 3;
const VT_GET_DEVICE_STATE: usize = 9;
const VT_GET_DEVICE_DATA: usize = 10;
const VT_SET_COOPERATIVE_LEVEL: usize = 13;

// Originais (trampolins) para as variantes A [0] e W [1] dos dispositivos.
static ORIG_GET_DEVICE_STATE: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static ORIG_GET_DEVICE_DATA: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static ORIG_SET_COOP: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];

/// Tipo de cada dispositivo DirectInput (ponteiro -> tipo), para separar mouse de teclado.
static DEVICE_TYPES: Mutex<Vec<(usize, u8)>> = Mutex::new(Vec::new());

unsafe fn device_type(device: *mut c_void) -> u8 {
    let key = device as usize;
    if let Some(&(_, kind)) = DEVICE_TYPES.lock().unwrap().iter().find(|(d, _)| *d == key) {
        return kind;
    }
    let vtable = unsafe { *(device as *const *const usize) };
    let get_caps: GetCapabilitiesFn =
        unsafe { std::mem::transmute(*vtable.add(VT_GET_CAPABILITIES)) };
    let mut caps = DiDevCaps { size: size_of::<DiDevCaps>() as u32, flags: 0, dev_type: 0, rest: [0; 8] };
    let kind = if unsafe { get_caps(device, &mut caps) } >= 0 { (caps.dev_type & 0xff) as u8 } else { 0 };
    DEVICE_TYPES.lock().unwrap().push((key, kind));
    log!("DirectInput: dispositivo {key:#x} tipo {kind:#x}");
    kind
}

unsafe extern "system" fn get_device_state<const I: usize>(
    this: *mut c_void,
    size: u32,
    data: *mut c_void,
) -> i32 {
    let original: GetDeviceStateFn =
        unsafe { std::mem::transmute(ORIG_GET_DEVICE_STATE[I].load(Ordering::Relaxed)) };
    let result = unsafe { original(this, size, data) };
    if result < 0 || data.is_null() {
        return result;
    }
    let kind = unsafe { device_type(this) };
    // Controle pelo DirectInput: DIJOYSTATE (80 bytes) ou DIJOYSTATE2 (272).
    if (DEVTYPE_JOYSTICK..=DEVTYPE_DRIVING).contains(&kind) && (size == 80 || size == 272) {
        unsafe { capture_dinput_joystick(data.cast::<u8>()) };
    }
    if !suppressed() {
        return result;
    }
    // DIMOUSESTATE (16 bytes) ou DIMOUSESTATE2 (20): x, y, z e botões.
    if (size == 16 || size == 20) && kind == DEVTYPE_MOUSE {
        let words = data as *const i32;
        let buttons = unsafe { data.cast::<u8>().add(12) };
        let mut mouse = MOUSE.lock().unwrap();
        unsafe {
            mouse.dx += *words as f32;
            mouse.dy += *words.add(1) as f32;
            mouse.wheel += *words.add(2) as f32 / 120.0;
            for (i, button) in mouse.buttons.iter_mut().enumerate() {
                *button = *buttons.add(i) & 0x80 != 0;
            }
        }
        mouse.seen = true;
    }
    unsafe { std::ptr::write_bytes(data.cast::<u8>(), 0, size as usize) };
    result
}

unsafe extern "system" fn get_device_data<const I: usize>(
    this: *mut c_void,
    object_size: u32,
    objects: *mut DiDeviceObjectData,
    count: *mut u32,
    flags: u32,
) -> i32 {
    let original: GetDeviceDataFn =
        unsafe { std::mem::transmute(ORIG_GET_DEVICE_DATA[I].load(Ordering::Relaxed)) };
    let result = unsafe { original(this, object_size, objects, count, flags) };
    if result < 0 || count.is_null() || !suppressed() {
        return result;
    }
    if !objects.is_null() && unsafe { device_type(this) } == DEVTYPE_MOUSE {
        let mut mouse = MOUSE.lock().unwrap();
        for i in 0..unsafe { *count } as usize {
            let entry = unsafe { &*(objects.cast::<u8>().add(i * object_size as usize) as *const DiDeviceObjectData) };
            match entry.ofs {
                DIMOFS_X => mouse.dx += entry.data as i32 as f32,
                DIMOFS_Y => mouse.dy += entry.data as i32 as f32,
                DIMOFS_Z => mouse.wheel += entry.data as i32 as f32 / 120.0,
                ofs @ DIMOFS_BUTTON0..=14 => {
                    mouse.buttons[(ofs - DIMOFS_BUTTON0) as usize] = entry.data & 0x80 != 0;
                }
                _ => {}
            }
        }
        mouse.seen = true;
    }
    // O jogo não recebe nenhum evento enquanto o menu está aberto.
    unsafe { *count = 0 };
    result
}

/// Só registra no log como o jogo configura cada dispositivo (exclusivo ou não).
unsafe extern "system" fn set_cooperative_level<const I: usize>(
    this: *mut c_void,
    hwnd: *mut c_void,
    flags: u32,
) -> i32 {
    let original: SetCooperativeLevelFn =
        unsafe { std::mem::transmute(ORIG_SET_COOP[I].load(Ordering::Relaxed)) };
    let kind = unsafe { device_type(this) };
    log!("DirectInput: SetCooperativeLevel tipo {kind:#x} flags {flags:#x}");
    unsafe { original(this, hwnd, flags) }
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const IID_IDIRECTINPUT8A: Guid =
    Guid(0xBF798030, 0x483A, 0x4DA2, [0xAA, 0x99, 0x5D, 0x64, 0xED, 0x36, 0x97, 0x00]);
const IID_IDIRECTINPUT8W: Guid =
    Guid(0xBF798031, 0x483A, 0x4DA2, [0xAA, 0x99, 0x5D, 0x64, 0xED, 0x36, 0x97, 0x00]);
const GUID_SYS_MOUSE: Guid =
    Guid(0x6F1D2B60, 0xD5A0, 0x11CF, [0xBF, 0xC7, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00]);

type DirectInput8CreateFn =
    unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void, *mut c_void) -> i32;
type CreateDeviceFn =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void, *mut c_void) -> i32;
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

/// Cria um mouse DirectInput nosso só para achar a vtable (que o jogo também usa).
unsafe fn dinput_device_vtable(iid: &Guid) -> Option<*const usize> {
    unsafe {
        let module = LoadLibraryW(w!("dinput8.dll")).ok()?;
        let create: DirectInput8CreateFn =
            std::mem::transmute(GetProcAddress(module, s!("DirectInput8Create"))?);
        let instance = GetModuleHandleW(hudhook::windows::core::PCWSTR::null()).ok()?;
        let mut dinput: *mut c_void = std::ptr::null_mut();
        if create(instance.0, 0x0800, iid, &mut dinput, std::ptr::null_mut()) < 0 || dinput.is_null() {
            return None;
        }
        let dinput_vtable = *(dinput as *const *const usize);
        let create_device: CreateDeviceFn = std::mem::transmute(*dinput_vtable.add(3));
        let release_dinput: ReleaseFn = std::mem::transmute(*dinput_vtable.add(2));
        let mut device: *mut c_void = std::ptr::null_mut();
        let ok = create_device(dinput, &GUID_SYS_MOUSE, &mut device, std::ptr::null_mut()) >= 0
            && !device.is_null();
        let vtable = ok.then(|| *(device as *const *const usize));
        if ok {
            let release_device: ReleaseFn = std::mem::transmute(*(*(device as *const *const usize)).add(2));
            release_device(device);
        }
        release_dinput(dinput);
        vtable
    }
}

// ---------------------------------------------------------------------------------------
// Cursor
// ---------------------------------------------------------------------------------------

static ORIG_SET_CURSOR_POS: AtomicUsize = AtomicUsize::new(0);
static ORIG_CLIP_CURSOR: AtomicUsize = AtomicUsize::new(0);
/// Último retângulo que o jogo pediu para `ClipCursor` (para devolver ao fechar o menu).
static LAST_CLIP: Mutex<Option<[i32; 4]>> = Mutex::new(None);

type SetCursorPosFn = unsafe extern "system" fn(i32, i32) -> i32;
type ClipCursorFn = unsafe extern "system" fn(*const [i32; 4]) -> i32;

unsafe extern "system" fn set_cursor_pos(x: i32, y: i32) -> i32 {
    if suppressed() {
        return 1;
    }
    let original: SetCursorPosFn =
        unsafe { std::mem::transmute(ORIG_SET_CURSOR_POS.load(Ordering::Relaxed)) };
    unsafe { original(x, y) }
}

unsafe extern "system" fn clip_cursor(rect: *const [i32; 4]) -> i32 {
    *LAST_CLIP.lock().unwrap() = (!rect.is_null()).then(|| unsafe { *rect });
    let original: ClipCursorFn =
        unsafe { std::mem::transmute(ORIG_CLIP_CURSOR.load(Ordering::Relaxed)) };
    if suppressed() {
        return unsafe { original(std::ptr::null()) };
    }
    unsafe { original(rect) }
}

fn call_clip(rect: Option<[i32; 4]>) {
    let address = ORIG_CLIP_CURSOR.load(Ordering::Relaxed);
    if address == 0 {
        return;
    }
    let original: ClipCursorFn = unsafe { std::mem::transmute(address) };
    let pointer = rect.as_ref().map_or(std::ptr::null(), |r| r as *const _);
    unsafe { original(pointer) };
}

fn free_clip() {
    call_clip(None);
}

fn restore_clip() {
    let rect = *LAST_CLIP.lock().unwrap();
    call_clip(rect);
}

/// Janela do jogo (vista no procedimento de janela), para converter a posição do cursor.
static WINDOW: AtomicUsize = AtomicUsize::new(0);

pub fn remember_window(hwnd: *mut c_void) {
    if !hwnd.is_null() {
        WINDOW.store(hwnd as usize, Ordering::Relaxed);
    }
}

pub struct CursorPoll {
    /// Posição em coordenadas do ImGui (resolução de renderização do jogo).
    pub position: [f32; 2],
    /// Posição na tela, para saber se o cursor se mexeu.
    pub screen: [i32; 2],
    pub buttons: [bool; 3],
}

/// Lê o cursor do Windows direto, sem depender das mensagens da janela.
pub fn poll_cursor(display_size: [f32; 2]) -> Option<CursorPoll> {
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos};

    let hwnd = HWND(WINDOW.load(Ordering::Relaxed) as *mut c_void);
    if hwnd.0.is_null() {
        return None;
    }
    unsafe {
        let mut screen = POINT::default();
        GetCursorPos(&mut screen).ok()?;
        let mut client = screen;
        if !ScreenToClient(hwnd, &mut client).as_bool() {
            return None;
        }
        let mut rect = RECT::default();
        GetClientRect(hwnd, &mut rect).ok()?;
        let (width, height) = ((rect.right - rect.left) as f32, (rect.bottom - rect.top) as f32);
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        let down = |key: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| {
            (GetAsyncKeyState(i32::from(key.0)) as u16) & 0x8000 != 0
        };
        Some(CursorPoll {
            position: [
                client.x as f32 * display_size[0] / width,
                client.y as f32 * display_size[1] / height,
            ],
            screen: [screen.x, screen.y],
            buttons: [down(VK_LBUTTON), down(VK_RBUTTON), down(VK_MBUTTON)],
        })
    }
}

/// Põe o cursor do Windows no centro da janela do jogo (ignorando o bloqueio do jogo).
pub fn center_cursor() {
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

    let address = ORIG_SET_CURSOR_POS.load(Ordering::Relaxed);
    let hwnd = HWND(WINDOW.load(Ordering::Relaxed) as *mut c_void);
    if address == 0 || hwnd.0.is_null() {
        return;
    }
    let original: SetCursorPosFn = unsafe { std::mem::transmute(address) };
    unsafe {
        let mut rect = RECT::default();
        if GetClientRect(hwnd, &mut rect).is_err() {
            return;
        }
        let mut center = POINT { x: rect.right / 2, y: rect.bottom / 2 };
        if ClientToScreen(hwnd, &mut center).as_bool() {
            original(center.x, center.y);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Controle (XInput)
// ---------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Gamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

#[repr(C)]
struct XInputState {
    packet: u32,
    gamepad: Gamepad,
}

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

/// [0] = XInputGetState, [1] = ordinal 100 (XInputGetStateEx, inclui o botão Guide).
static ORIG_XINPUT: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// Função real (sem gancho) para nós mesmos lermos o controle.
static REAL_XINPUT: AtomicUsize = AtomicUsize::new(0);

/// Último estado do controle que o próprio jogo recebeu, e quando. Capturar aqui funciona
/// também quando o controle chega emulado (Steam Input), o que uma leitura direta não vê.
/// Um por índice de controle (0 a 3), para que o estado de um não esconda o de outro.
static CAPTURED_XINPUT: Mutex<[Option<(Gamepad, Instant)>; 4]> = Mutex::new([None; 4]);
/// Controle lido pelo jogo via DirectInput (ex.: DualShock sem Steam Input).
static CAPTURED_DINPUT: Mutex<Option<(Gamepad, Instant)>> = Mutex::new(None);
/// Uma captura vale por este tempo; depois disso o controle é considerado solto.
const CAPTURE_FRESH: Duration = Duration::from_millis(250);

// ---------------------------------------------------------------------------------------
// Atalhos do controle (segurar), detectados aqui dentro do gancho
// ---------------------------------------------------------------------------------------

/// Tempo segurando um atalho para ele disparar.
const COMBO_HOLD: Duration = Duration::from_millis(500);
/// Quanto tempo um toque curto é repassado ao jogo depois de soltar.
const TAP_INJECT: Duration = Duration::from_millis(80);

/// Máscaras XInput dos atalhos: [0] menu de opções, [1] radar expandido.
static COMBOS: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
/// Atalho disparado, esperando o render consumir.
static TRIGGERED: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Botões que o jogo não recebe agora (ex.: direcional com o radar aberto).
static STRIP_BUTTONS: AtomicU32 = AtomicU32::new(0);

pub fn set_combos(menu: u16, big_map: u16) {
    COMBOS[0].store(u32::from(menu), Ordering::Relaxed);
    COMBOS[1].store(u32::from(big_map), Ordering::Relaxed);
}

pub fn set_stripped_buttons(mask: u16) {
    STRIP_BUTTONS.store(u32::from(mask), Ordering::Relaxed);
}

/// true uma vez por disparo do atalho do menu.
pub fn take_menu_trigger() -> bool {
    TRIGGERED[0].swap(false, Ordering::Relaxed)
}

/// true uma vez por disparo do atalho do radar.
pub fn take_big_map_trigger() -> bool {
    TRIGGERED[1].swap(false, Ordering::Relaxed)
}

#[derive(Clone, Copy)]
struct ComboState {
    since: Option<Instant>,
    fired: bool,
    inject_until: Option<Instant>,
}

const COMBO_IDLE: ComboState = ComboState { since: None, fired: false, inject_until: None };

/// Por índice de controle e por atalho.
static COMBO_STATES: Mutex<[[ComboState; 2]; 4]> = Mutex::new([[COMBO_IDLE; 2]; 4]);

/// Detecta os atalhos e decide o que o jogo vê. Atalhos de um botão só (ex.: L3) ficam
/// escondidos do jogo enquanto seguram: soltos antes do tempo, viram um toque curto
/// repassado ao jogo (agachar/travar a mira continuam funcionando); segurados até o fim,
/// disparam o atalho e o jogo nunca os vê. Atalhos de vários botões não são escondidos,
/// para não atrapalhar, por exemplo, a defesa no LB.
fn filter_for_game(index: u32, real: u16) -> u16 {
    let now = Instant::now();
    let mut game = real;
    let mut states = COMBO_STATES.lock().unwrap();
    let Some(states) = states.get_mut(index as usize) else {
        return game;
    };
    for (k, state) in states.iter_mut().enumerate() {
        let mask = COMBOS[k].load(Ordering::Relaxed) as u16;
        if mask == 0 {
            *state = COMBO_IDLE;
            continue;
        }
        let single = mask.count_ones() == 1;
        if real & mask == mask {
            if !state.fired {
                let since = *state.since.get_or_insert(now);
                if now.duration_since(since) >= COMBO_HOLD {
                    state.fired = true;
                    TRIGGERED[k].store(true, Ordering::Relaxed);
                }
            }
            if single {
                game &= !mask;
            }
        } else {
            if state.since.take().is_some() && !state.fired && single {
                state.inject_until = Some(now + TAP_INJECT);
            }
            if real & mask == 0 {
                state.fired = false;
            }
        }
        if let Some(until) = state.inject_until {
            if now < until {
                game |= mask;
            } else {
                state.inject_until = None;
            }
        }
    }
    game & !(STRIP_BUTTONS.load(Ordering::Relaxed) as u16)
}

unsafe extern "system" fn xinput_get_state<const I: usize>(index: u32, state: *mut XInputState) -> u32 {
    let original: XInputGetStateFn =
        unsafe { std::mem::transmute(ORIG_XINPUT[I].load(Ordering::Relaxed)) };
    let result = unsafe { original(index, state) };
    if result == 0 && !state.is_null() {
        let gamepad = unsafe { (*state).gamepad };
        // Sempre o estado mais recente: soltar o botão tem que valer na hora,
        // senão o ImGui acha que ele continua apertado e repete a navegação.
        if let Some(slot) = CAPTURED_XINPUT.lock().unwrap().get_mut(index as usize) {
            *slot = Some((gamepad, Instant::now()));
        }
        if suppressed() {
            // O filtro roda mesmo assim, para os atalhos funcionarem com o menu aberto.
            filter_for_game(index, gamepad.buttons);
            unsafe { (*state).gamepad = Gamepad::default() };
        } else {
            let buttons = filter_for_game(index, gamepad.buttons);
            unsafe { (*state).gamepad.buttons = buttons };
        }
    }
    result
}

/// Converte um DIJOYSTATE (layout de controle PlayStation no DirectInput) para o formato XInput.
/// Só botões e direcional; os eixos dependem da faixa que o jogo configurou.
unsafe fn capture_dinput_joystick(data: *const u8) {
    let pov = unsafe { (data.add(32) as *const u32).read_unaligned() };
    let button = |i: usize| unsafe { *data.add(48 + i) } & 0x80 != 0;
    let mut buttons = 0u16;
    // DualShock no DirectInput: 0 Quadrado, 1 X, 2 Círculo, 3 Triângulo, 4 L1, 5 R1,
    // 8 Share, 9 Options, 10 L3, 11 R3.
    for (index, mask) in [
        (1, 0x1000u16), // X -> A
        (2, 0x2000),    // Círculo -> B
        (0, 0x4000),    // Quadrado -> X
        (3, 0x8000),    // Triângulo -> Y
        (4, 0x0100),
        (5, 0x0200),
        (8, 0x0020),
        (9, 0x0010),
        (10, 0x0040),
        (11, 0x0080),
    ] {
        if button(index) {
            buttons |= mask;
        }
    }
    if pov & 0xffff != 0xffff {
        let angle = pov / 100;
        if angle >= 315 || angle <= 45 {
            buttons |= 0x0001;
        }
        if (45..=135).contains(&angle) {
            buttons |= 0x0008;
        }
        if (135..=225).contains(&angle) {
            buttons |= 0x0002;
        }
        if (225..=315).contains(&angle) {
            buttons |= 0x0004;
        }
    }
    *CAPTURED_DINPUT.lock().unwrap() =
        Some((Gamepad { buttons, ..Gamepad::default() }, Instant::now()));
}

/// Junta os controles XInput com leitura recente: botões somados, analógicos do controle
/// que estiver mais inclinado.
fn fresh_xinput() -> Option<Gamepad> {
    let captured = CAPTURED_XINPUT.lock().unwrap();
    let mut merged: Option<Gamepad> = None;
    for (gamepad, _) in captured.iter().flatten().filter(|(_, when)| when.elapsed() < CAPTURE_FRESH) {
        let tilt = |g: &Gamepad| {
            i32::from(g.thumb_lx).abs() + i32::from(g.thumb_ly).abs()
                + i32::from(g.thumb_rx).abs() + i32::from(g.thumb_ry).abs()
        };
        merged = Some(match merged {
            None => *gamepad,
            Some(current) => {
                let mut base = if tilt(gamepad) > tilt(&current) { *gamepad } else { current };
                base.buttons = current.buttons | gamepad.buttons;
                base.left_trigger = current.left_trigger.max(gamepad.left_trigger);
                base.right_trigger = current.right_trigger.max(gamepad.right_trigger);
                base
            }
        });
    }
    merged
}

fn fresh(capture: &Mutex<Option<(Gamepad, Instant)>>) -> Option<Gamepad> {
    capture
        .lock()
        .unwrap()
        .filter(|(_, when)| when.elapsed() < CAPTURE_FRESH)
        .map(|(gamepad, _)| gamepad)
}

/// Índice do controle conectado e quantos frames faltam para procurar de novo.
/// Consultar índices desconectados todo frame é lento no XInput.
static PAD_INDEX: Mutex<(Option<u32>, u32)> = Mutex::new((None, 0));

/// Estado do controle: o que o jogo recebeu (XInput ou DirectInput) e, se o jogo não
/// estiver lendo nada, uma leitura direta do XInput.
pub fn read_gamepad() -> Option<Gamepad> {
    let xinput = fresh_xinput();
    let dinput = fresh(&CAPTURED_DINPUT);
    match (xinput, dinput) {
        (Some(mut x), Some(d)) => {
            x.buttons |= d.buttons;
            return Some(x);
        }
        (Some(x), None) => return Some(x),
        (None, Some(d)) => return Some(d),
        (None, None) => {}
    }
    read_xinput_directly()
}

fn read_xinput_directly() -> Option<Gamepad> {
    let address = REAL_XINPUT.load(Ordering::Relaxed);
    if address == 0 {
        return None;
    }
    let get_state: XInputGetStateFn = unsafe { std::mem::transmute(address) };
    let read = |index: u32| {
        let mut state = XInputState { packet: 0, gamepad: Gamepad::default() };
        (unsafe { get_state(index, &mut state) } == 0).then_some(state.gamepad)
    };

    let mut pad = PAD_INDEX.lock().unwrap();
    if let Some(index) = pad.0 {
        if let Some(gamepad) = read(index) {
            return Some(gamepad);
        }
        pad.0 = None;
    }
    if pad.1 > 0 {
        pad.1 -= 1;
        return None;
    }
    pad.1 = 120;
    let found = (0..4).find_map(|index| read(index).map(|g| (index, g)))?;
    pad.0 = Some(found.0);
    Some(found.1)
}

// ---------------------------------------------------------------------------------------
// Instalação
// ---------------------------------------------------------------------------------------

/// Cria e ativa um gancho; devolve o trampolim (a função original).
unsafe fn hook(name: &str, target: *mut c_void, detour: *mut c_void) -> Option<usize> {
    match unsafe { MhHook::new(target, detour) } {
        Ok(hook) => {
            if let Err(e) = unsafe { hook.queue_enable() } {
                log!("{name}: falha ao ativar: {e:?}");
                return None;
            }
            log!("{name}: gancho criado em {target:p}");
            Some(hook.trampoline() as usize)
        }
        Err(e) => {
            log!("{name}: falha ao criar gancho: {e:?}");
            None
        }
    }
}

/// Instala os ganchos de entrada. Chamado uma vez, depois do hudhook.
pub fn install() {
    unsafe {
        // O hudhook já inicializou o MinHook; aqui só garante.
        let _ = MH_Initialize();

        if let Ok(user32) = GetModuleHandleW(w!("user32.dll")) {
            if let Some(f) = GetProcAddress(user32, s!("SetCursorPos")) {
                if let Some(t) = hook("SetCursorPos", f as *mut c_void, set_cursor_pos as *mut c_void) {
                    ORIG_SET_CURSOR_POS.store(t, Ordering::SeqCst);
                }
            }
            if let Some(f) = GetProcAddress(user32, s!("ClipCursor")) {
                if let Some(t) = hook("ClipCursor", f as *mut c_void, clip_cursor as *mut c_void) {
                    ORIG_CLIP_CURSOR.store(t, Ordering::SeqCst);
                }
            }
        }

        // Variantes A e W podem ter vtables diferentes; ganchos repetidos são ignorados.
        let mut hooked: Vec<usize> = Vec::new();
        for (slot, iid) in [(0usize, &IID_IDIRECTINPUT8A), (1, &IID_IDIRECTINPUT8W)] {
            let Some(vtable) = dinput_device_vtable(iid) else {
                log!("DirectInput: não consegui criar dispositivo ({slot})");
                continue;
            };
            let entries: [(usize, &str, *mut c_void, &[AtomicUsize; 2]); 3] = [
                (
                    VT_GET_DEVICE_STATE,
                    "GetDeviceState",
                    if slot == 0 { get_device_state::<0> as *mut c_void } else { get_device_state::<1> as *mut c_void },
                    &ORIG_GET_DEVICE_STATE,
                ),
                (
                    VT_GET_DEVICE_DATA,
                    "GetDeviceData",
                    if slot == 0 { get_device_data::<0> as *mut c_void } else { get_device_data::<1> as *mut c_void },
                    &ORIG_GET_DEVICE_DATA,
                ),
                (
                    VT_SET_COOPERATIVE_LEVEL,
                    "SetCooperativeLevel",
                    if slot == 0 { set_cooperative_level::<0> as *mut c_void } else { set_cooperative_level::<1> as *mut c_void },
                    &ORIG_SET_COOP,
                ),
            ];
            for (index, name, detour, originals) in entries {
                let target = *vtable.add(index);
                if let Some(position) = hooked.iter().position(|&t| t == target) {
                    // Mesmo código para A e W: reaproveita o trampolim do outro slot.
                    let _ = position;
                    originals[slot].store(originals[1 - slot].load(Ordering::SeqCst), Ordering::SeqCst);
                    continue;
                }
                if let Some(t) = hook(&format!("DirectInput {name} [{slot}]"), target as *mut c_void, detour) {
                    originals[slot].store(t, Ordering::SeqCst);
                    hooked.push(target);
                }
            }
        }

        match LoadLibraryW(w!("xinput1_4.dll")) {
            Ok(xinput) => {
                if let Some(f) = GetProcAddress(xinput, s!("XInputGetState")) {
                    REAL_XINPUT.store(f as usize, Ordering::SeqCst);
                    if let Some(t) = hook("XInputGetState", f as *mut c_void, xinput_get_state::<0> as *mut c_void) {
                        ORIG_XINPUT[0].store(t, Ordering::SeqCst);
                        REAL_XINPUT.store(t, Ordering::SeqCst);
                    }
                }
                // Ordinal 100: XInputGetStateEx, usado por alguns jogos.
                if let Some(f) = GetProcAddress(xinput, PCSTR(100 as *const u8)) {
                    if let Some(t) = hook("XInputGetStateEx", f as *mut c_void, xinput_get_state::<1> as *mut c_void) {
                        ORIG_XINPUT[1].store(t, Ordering::SeqCst);
                    }
                }
            }
            Err(e) => log!("xinput1_4.dll: {e:?}"),
        }

        let status = MH_ApplyQueued();
        log!("MinHook: ganchos aplicados ({status:?})");
    }
}
