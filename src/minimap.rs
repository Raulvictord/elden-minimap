use std::collections::{HashMap, VecDeque};
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};


use hudhook::imgui::{
    BackendFlags, ConfigFlags, Condition, Context, DrawListMut, FontSource, ImColor32, Io, Key,
    MouseButton, TextureId, Ui, WindowFlags,
};
use hudhook::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use hudhook::{BeforeWndProc, ImguiRenderLoop, MessageFilter, RenderContext};

use crate::config::{
    Config, Corner, ZOOM_MAX, pad_combo_name,
};
use crate::input::{self, Gamepad};
use crate::panel::{Nav, NavEvent, OPTIONS_MENU, Outcome, Panel, RADAR_PANEL, Values};
use crate::game::{self, MfgIcon, PointKind, Snapshot};
use crate::maptiles::{self, Loader, MapId, TILE, WindowKind};

const TRAIL_SPACING: f32 = 1.5;
const TRAIL_LENGTH: usize = 800;
const TELEPORT_DISTANCE: f32 = 150.0;
const FONT_SIZE: f32 = 13.0;
/// Radius of the map disc at 1080p.
const RADIUS: f32 = 96.0;
/// Map pixels (meters) the window must extend past the player: the widest zoom plus slack.
const WINDOW_MARGIN: f32 = ZOOM_MAX + 20.0;
/// Maior zoom do radar servido pela janela larga (2 m/pixel); acima disso, o mapa inteiro.
const WIDE_MAX_ZOOM: f32 = 800.0;
/// O mesmo que `WINDOW_MARGIN`, para a janela larga.
const WIDE_WINDOW_MARGIN: f32 = WIDE_MAX_ZOOM + 40.0;
/// Segments of the textured map disc.
const DISC_SEGMENTS: usize = 72;

const FRAME_PNG: &[u8] = include_bytes!("../assets/frame.png");
const ARROW_PNG: &[u8] = include_bytes!("../assets/arrow.png");
const BEACON_PNG: &[u8] = include_bytes!("../assets/marker.png");
/// Map for Goblins' icons, 48px cells, 9 per row (see `game::MFG_ICON_COUNT`).
const MFG_ICONS_PNG: &[u8] = include_bytes!("../assets/mfg_icons.png");
const MFG_ICON_COLUMNS: u16 = 9;
const MFG_ICON_ROWS: u16 = game::MFG_ICON_COUNT.div_ceil(MFG_ICON_COLUMNS);
/// Map radius as a fraction of frame.png's width: just past the widest point of its hole
/// (measured 0.387 to 0.406) so the map always reaches under the frame.
const FRAME_HOLE: f32 = 0.408;
/// Point of arrow.png it turns around: the middle of the arrowhead, not of the canvas.
const ARROW_PIVOT: [f32; 2] = [0.5, 603.0 / 1254.0];

const PALE_GOLD: [u8; 3] = [214, 196, 150];
const BRIGHT_GOLD: [u8; 3] = [255, 222, 150];
const BACKGROUND: [u8; 3] = [24, 20, 15];
const BLACK: [u8; 3] = [0, 0, 0];

const PAD_START: u16 = 0x0010;
const PAD_UP: u16 = 0x0001;
const PAD_DOWN: u16 = 0x0002;
const PAD_LEFT: u16 = 0x0004;
const PAD_RIGHT: u16 = 0x0008;
const PAD_DPAD: u16 = PAD_UP | PAD_DOWN | PAD_LEFT | PAD_RIGHT;
/// Zona morta dos analógicos do XInput (valor recomendado pela Microsoft).
const STICK_DEADZONE: f32 = 7849.0;

/// Botões do XInput -> teclas de controle do ImGui.
const PAD_KEYS: [(u16, Key); 14] = [
    (0x0001, Key::GamepadDpadUp),
    (0x0002, Key::GamepadDpadDown),
    (0x0004, Key::GamepadDpadLeft),
    (0x0008, Key::GamepadDpadRight),
    (0x0010, Key::GamepadStart),
    (0x0020, Key::GamepadBack),
    (0x0040, Key::GamepadL3),
    (0x0080, Key::GamepadR3),
    (0x0100, Key::GamepadL1),
    (0x0200, Key::GamepadR1),
    (0x1000, Key::GamepadFaceDown),
    (0x2000, Key::GamepadFaceRight),
    (0x4000, Key::GamepadFaceLeft),
    (0x8000, Key::GamepadFaceUp),
];

pub struct Minimap {
    config: Config,
    /// False on game versions the mod can't read, see `lib.rs`.
    supported: bool,
    /// Seconds the update notice has been on screen.
    notice_time: f32,
    loader: Loader,
    frame: Option<TextureId>,
    arrow: Option<TextureId>,
    beacon: Option<TextureId>,
    mfg_icons: Option<TextureId>,
    mfg_api_icons: Option<IconAtlas>,
    /// Texturas do mapa por tipo de janela (`WindowKind`: perto e larga).
    map_textures: [Option<TextureId>; 3],
    /// What each texture currently shows.
    map_windows: [Option<(MapId, [i32; 2])>; 3],
    requested_windows: [Option<maptiles::Request>; 3],
    font_display_height: f32,
    last: Option<Snapshot>,
    camera_forward: [f32; 2],
    camera_right: [f32; 2],
    trail: VecDeque<[f32; 2]>,
    trail_space: i32,
    visible: bool,
    alpha: f32,
    /// Displayed facing as a world angle, where 0 is north (+Z).
    facing_yaw: Option<f32>,
    /// Onde o menu grava as opções.
    ini_path: PathBuf,
    /// Menu de opções aberto (o jogo não recebe teclado/mouse enquanto isso).
    show_menu: bool,
    /// Mensagem do último "Salvar" e por quantos segundos ainda mostrá-la.
    save_status: Option<(String, f32)>,
    /// O menu acabou de abrir: dá o foco à janela (para a navegação pelo controle).
    menu_just_opened: bool,
    /// Botões do controle no frame anterior.
    pad_previous: u16,
    /// Depois de fechar o menu, o jogo só volta a receber o controle quando tudo for solto
    /// (senão o Start que fechou o menu abriria o menu do jogo).
    wait_pad_release: bool,
    /// O cursor do Windows se mexeu desde que o menu abriu (então ele é a fonte do mouse).
    cursor_works: bool,
    last_cursor: Option<[i32; 2]>,
    /// Posição do mouse do ImGui quando ela vem dos movimentos do DirectInput.
    dinput_mouse: Option<[f32; 2]>,
    /// Radar expandido aberto.
    big_map: bool,
    /// Navegação pelo controle no painel do radar e no menu de opções.
    radar_nav: Nav,
    menu_nav: Nav,
    /// Zoom e opacidade do que está sendo desenhado neste frame (minimapa ou radar).
    active_zoom: f32,
    active_opacity: f32,
}

impl Minimap {
    pub fn new(game_dir: &Path, config: Config, ini_path: PathBuf, supported: bool) -> Self {
        Self {
            ini_path,
            show_menu: false,
            save_status: None,
            menu_just_opened: false,
            pad_previous: 0,
            wait_pad_release: false,
            cursor_works: false,
            last_cursor: None,
            dinput_mouse: None,
            big_map: false,
            radar_nav: Nav::default(),
            menu_nav: Nav::default(),
            active_zoom: config.zoom,
            active_opacity: config.opacity,
            config,
            supported,
            notice_time: 0.0,
            loader: Loader::spawn(game_dir),
            frame: None,
            arrow: None,
            beacon: None,
            mfg_icons: None,
            mfg_api_icons: None,
            map_textures: [None, None, None],
            map_windows: [None, None, None],
            requested_windows: [None, None, None],
            font_display_height: 1080.0,
            last: None,
            camera_forward: [0.0, 1.0],
            camera_right: [1.0, 0.0],
            trail: VecDeque::new(),
            trail_space: 0,
            visible: true,
            alpha: 0.0,
            facing_yaw: None,
        }
    }
}

impl ImguiRenderLoop for Minimap {
    fn initialize<'a>(&'a mut self, ctx: &mut Context, render_context: &'a mut dyn RenderContext) {
        ctx.set_ini_filename(None);
        // The display can still be 0 high here, which would bake a 0 px font.
        let height = ctx.io().display_size[1];
        if height > 0.0 {
            self.font_display_height = height;
        }
        // The first font added becomes the default one.
        let path = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default())
            .join(r"Fonts\georgiab.ttf");
        if let Ok(data) = std::fs::read(path) {
            ctx.fonts().add_font(&[FontSource::TtfData {
                data: &data,
                size_pixels: FONT_SIZE * self.font_display_height / 1080.0,
                config: None,
            }]);
        }
        self.frame = load_png(render_context, FRAME_PNG);
        self.arrow = load_png(render_context, ARROW_PNG);
        self.beacon = load_png(render_context, BEACON_PNG);
        self.mfg_icons = load_png(render_context, MFG_ICONS_PNG);
        self.mfg_api_icons = IconAtlas::load(render_context);
    }

    fn before_render<'a>(
        &'a mut self,
        ctx: &mut Context,
        render_context: &'a mut dyn RenderContext,
    ) {
        // The font is baked once, so follow later resolution changes by scaling it.
        let height = ctx.io().display_size[1];
        ctx.io_mut().font_global_scale = height / self.font_display_height * self.config.size;
        // O jogo esconde o cursor; com o menu aberto o ImGui desenha o dele.
        ctx.io_mut().mouse_draw_cursor = self.show_menu;
        self.handle_menu_input(ctx.io_mut());

        // hudhook uploads on the game's queue and waits for the GPU. On loading screens that
        // queue can be waiting on the game, which deadlocks it.
        if !self.last.as_ref().is_some_and(in_control) {
            return;
        }
        for window in self.loader.poll() {
            let slot = window_slot(window.kind);
            let size = window.kind.pixels() as u32;
            let uploaded = match self.map_textures[slot] {
                Some(texture) => render_context
                    .replace_texture(texture, &window.rgba, size, size)
                    .is_ok(),
                None => match render_context.load_texture(&window.rgba, size, size) {
                    Ok(texture) => {
                        self.map_textures[slot] = Some(texture);
                        true
                    }
                    Err(_) => false,
                },
            };
            if uploaded {
                self.map_windows[slot] = Some((window.map, window.origin));
            } else {
                // Ask again next frame instead of waiting until the player nears the window's edge.
                self.requested_windows[slot] = None;
            }
        }
    }

    fn render(&mut self, ui: &mut Ui) {
        let pressed = |key: Option<_>| key.is_some_and(|key| ui.is_key_pressed_no_repeat(key));
        if pressed(self.config.toggle_key) {
            self.visible = !self.visible;
        }
        if pressed(self.config.zoom_key) {
            self.config.zoom = self.config.next_zoom_preset();
        }
        if pressed(self.config.menu_key) {
            self.set_menu(!self.show_menu);
        }
        if pressed(self.config.big_map_key) && !self.show_menu {
            self.set_big_map(!self.big_map);
        }
        if self.show_menu {
            self.options_window(ui);
        }
        if !self.supported {
            // Shown for a while after launch, then gone for good.
            const NOTICE_SECONDS: f32 = 20.0;
            self.notice_time += ui.io().delta_time;
            if self.visible && self.notice_time < NOTICE_SECONDS {
                self.alpha = (NOTICE_SECONDS - self.notice_time).min(1.0);
                self.draw_unsupported(ui);
            }
            return;
        }

        let snapshot = game::LATEST.lock().unwrap().clone();
        if let Some(snapshot) = &snapshot {
            self.update(snapshot);
        }
        // Characters turn instantly, so the arrow eases toward the facing in world space,
        // which keeps it from lagging behind camera turns.
        if let Some([x, z]) = snapshot.as_ref().and_then(|s| normalize(s.facing)) {
            let target = x.atan2(z);
            let current = self.facing_yaw.get_or_insert(target);
            *current += wrap_angle(target - *current) * (ui.io().delta_time * 14.0).min(1.0);
        }
        // Menus like the pause menu and world map draw where the minimap sits.
        let target = match &snapshot {
            Some(snapshot)
                if (self.visible || self.big_map)
                    && in_control(snapshot)
                    && !(self.config.hide_in_boss_fights && snapshot.boss_fight)
                    && !(self.config.hide_in_caves && snapshot.in_cave) =>
            {
                1.0
            }
            _ => 0.0,
        };
        self.alpha += (target - self.alpha) * (ui.io().delta_time * 12.0).min(1.0);
        // The last known state keeps drawing while the map fades out.
        if self.alpha < 0.01 {
            return;
        }
        self.active_zoom = if self.big_map { self.config.big_map_zoom } else { self.config.zoom };
        self.active_opacity =
            if self.big_map { self.config.big_map_opacity } else { self.config.opacity };
        // Marcadores um pouco além da borda do que está visível.
        game::set_marker_range(self.active_zoom * 1.1 + 50.0);
        if let Some(last) = &self.last {
            self.draw(ui, last);
        }
    }

    fn before_wnd_proc(&self, hwnd: HWND, _umsg: u32, _w: WPARAM, _l: LPARAM) -> BeforeWndProc {
        // Guarda a janela do jogo para converter a posição do cursor.
        input::remember_window(hwnd.0);
        BeforeWndProc::Continue
    }

    fn message_filter(&self, _io: &Io) -> MessageFilter {
        // Com o menu aberto, teclado e mouse vão só para o ImGui (o personagem não se mexe).
        if self.show_menu {
            MessageFilter::InputAll
        } else {
            MessageFilter::empty()
        }
    }
}

impl Minimap {
    /// Abre ou fecha o radar expandido.
    fn set_big_map(&mut self, open: bool) {
        if open != self.big_map {
            self.big_map = open;
            crate::log!("radar expandido {}", if open { "aberto" } else { "fechado" });
            if !open {
                // Guarda o que foi mudado pelo painel.
                self.save_config();
            }
        }
    }

    /// Aplica os eventos de navegação às opções. Devolve true se pediram para fechar.
    fn apply_nav(&mut self, events: Vec<NavEvent>) -> bool {
        let mut close = false;
        for event in events {
            let mut values = Values { config: &mut self.config, visible: &mut self.visible };
            match event {
                NavEvent::Adjust(setting, direction, repeat) => {
                    setting.adjust(&mut values, direction, repeat)
                }
                NavEvent::Activate(setting) => {
                    if let Outcome::Close = setting.activate(&mut values) {
                        close = true;
                    }
                }
                NavEvent::Back => close = true,
            }
        }
        close
    }

    /// Abre ou fecha o menu. Ao fechar, grava o ini.
    fn set_menu(&mut self, open: bool) {
        if open == self.show_menu {
            return;
        }
        self.show_menu = open;
        crate::log!("menu {}", if open { "aberto" } else { "fechado" });
        if open {
            self.menu_just_opened = true;
            self.cursor_works = false;
            self.last_cursor = None;
            self.dinput_mouse = None;
            // O bloqueio entra antes, para o jogo não puxar o cursor de volta.
            input::set_suppressed(true);
            input::center_cursor();
        } else {
            self.wait_pad_release = true;
            self.save_config();
        }
    }

    /// Roda antes de cada frame: atalho do controle, bloqueio da entrada do jogo, e repasse
    /// do controle e do mouse (vindo do DirectInput) para o ImGui.
    fn handle_menu_input(&mut self, io: &mut Io) {
        let dt = io.delta_time;
        let pad = input::read_gamepad().unwrap_or_default();
        let buttons = pad.buttons;
        let just_pressed = buttons & !self.pad_previous;
        self.pad_previous = buttons;

        // Atalhos segurados (padrão: L3 = menu, R3 = radar), detectados no gancho do XInput.
        input::set_combos(self.config.menu_pad, self.config.big_map_pad);
        if input::take_menu_trigger() {
            self.set_menu(!self.show_menu);
        }
        if self.show_menu && just_pressed & PAD_START != 0 {
            self.set_menu(false);
        }
        if input::take_big_map_trigger() && !self.show_menu {
            self.set_big_map(!self.big_map);
        }

        // Painel do radar: o direcional é dele (o jogo não o recebe enquanto isso).
        // Só com o radar visível: em menus do jogo, carregamentos etc. o direcional volta ao jogo.
        let panel_active =
            self.big_map && !self.show_menu && self.last.as_ref().is_some_and(in_control);
        input::set_stripped_buttons(if panel_active { PAD_DPAD } else { 0 });
        if panel_active {
            let events = self.radar_nav.step(RADAR_PANEL, buttons, just_pressed, dt);
            // No radar, B e "fechar" não valem (B é esquiva no jogo); fecha segurando R3.
            self.apply_nav(events);
        }
        if self.show_menu {
            let events = self.menu_nav.step(OPTIONS_MENU, buttons, just_pressed, dt);
            if self.apply_nav(events) {
                self.set_menu(false);
            }
        }

        if self.wait_pad_release && buttons == 0 {
            self.wait_pad_release = false;
        }
        input::set_suppressed(self.show_menu || self.wait_pad_release);

        io.config_flags |= ConfigFlags::NAV_ENABLE_KEYBOARD | ConfigFlags::NAV_ENABLE_GAMEPAD;
        io.backend_flags |= BackendFlags::HAS_GAMEPAD;
        let active = if self.show_menu { pad } else { Gamepad::default() };
        feed_gamepad(io, &active);

        // Mouse, de duas fontes:
        // 1. o cursor do Windows, lido direto (funciona se nada o prender no lugar);
        // 2. os movimentos que o jogo lê pelo DirectInput (se o cursor não se mexer).
        let mouse = input::take_mouse();
        let cursor = input::poll_cursor(io.display_size);
        if self.show_menu {
            let [width, height] = io.display_size;
            if let Some(cursor) = &cursor {
                if self.last_cursor.is_some_and(|last| last != cursor.screen) {
                    self.cursor_works = true;
                }
                self.last_cursor = Some(cursor.screen);
            }
            let position = match &cursor {
                Some(cursor) if self.cursor_works => {
                    Some(cursor.position)
                }
                _ if mouse.seen && (mouse.dx != 0.0 || mouse.dy != 0.0 || self.dinput_mouse.is_some()) => {
                    let [x, y] = *self.dinput_mouse.get_or_insert([width / 2.0, height / 2.0]);
                    let moved = [
                        (x + mouse.dx).clamp(0.0, width),
                        (y + mouse.dy).clamp(0.0, height),
                    ];
                    self.dinput_mouse = Some(moved);
                    Some(moved)
                }
                _ => self.dinput_mouse,
            };
            if let Some(position) = position {
                io.add_mouse_pos_event(position);
            }
            let polled = cursor.as_ref().map_or([false; 3], |c| c.buttons);
            for (i, button) in [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
                .into_iter()
                .enumerate()
            {
                io.add_mouse_button_event(button, polled[i] || mouse.buttons[i]);
            }
            if mouse.wheel != 0.0 {
                io.add_mouse_wheel_event([0.0, mouse.wheel]);
            }
        }
    }

    fn save_config(&mut self) {
        let message = match self.config.save(&self.ini_path) {
            Ok(()) => "Opções salvas em minimap.ini".to_owned(),
            Err(e) => {
                crate::log!("erro ao salvar {}: {e}", self.ini_path.display());
                format!("Erro ao salvar: {e}")
            }
        };
        self.save_status = Some((message, 3.0));
    }

    /// Menu de opções (L3 segurado ou INSERT), no mesmo estilo do painel do radar.
    /// Controle: direcional + A/B. Teclado: setas, Enter, Esc. Mouse: passar por cima escolhe,
    /// clicar à esquerda/direita do valor muda, clicar no nome liga/desliga, rodinha ajusta.
    fn options_window(&mut self, ui: &Ui) {
        let entries = OPTIONS_MENU;
        let [width, height] = ui.io().display_size;
        let scale = height / 1080.0;

        // Teclado (o jogo não recebe teclas com o menu aberto).
        if ui.is_key_pressed(Key::UpArrow) {
            self.menu_nav.move_by(entries, -1);
        }
        if ui.is_key_pressed(Key::DownArrow) {
            self.menu_nav.move_by(entries, 1);
        }
        let mut events = Vec::new();
        if let Some(setting) = self.menu_nav.setting(entries) {
            for (key, direction) in [(Key::LeftArrow, -1.0), (Key::RightArrow, 1.0)] {
                if ui.is_key_pressed_no_repeat(key) {
                    events.push(NavEvent::Adjust(setting, direction, false));
                } else if ui.is_key_pressed(key) {
                    events.push(NavEvent::Adjust(setting, direction, true));
                }
            }
            if ui.is_key_pressed_no_repeat(Key::Enter) || ui.is_key_pressed_no_repeat(Key::KeypadEnter) {
                events.push(NavEvent::Activate(setting));
            }
        }
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            events.push(NavEvent::Back);
        }

        let key = |k: Option<Key>| k.map_or_else(|| "nenhuma".to_owned(), |k| format!("{k:?}"));
        let mut footer = vec![
            "Controle: direcional escolhe e muda, A confirma, B fecha".to_owned(),
            "Teclado: setas, Enter, Esc   |   Mouse: clique e rodinha".to_owned(),
            format!(
                "Atalhos: segure {} (menu) / {} (radar)   |   {} / {} no teclado",
                pad_combo_name(self.config.menu_pad),
                pad_combo_name(self.config.big_map_pad),
                key(self.config.menu_key),
                key(self.config.big_map_key),
            ),
        ];
        if let Some((message, seconds)) = &mut self.save_status {
            footer.push(message.clone());
            *seconds -= ui.io().delta_time;
            if *seconds <= 0.0 {
                self.save_status = None;
            }
        }

        let mouse_moved = ui.io().mouse_delta != [0.0, 0.0];
        let wheel = ui.io().mouse_wheel;
        let mouse_x = ui.io().mouse_pos[0];
        let mut hovered = None;
        let mut clicked = None;
        let focus = std::mem::take(&mut self.menu_just_opened);
        let font_scale = 1.0 / self.config.size;
        let (config, visible, selected) = (&self.config, self.visible, self.menu_nav.selected);
        ui.window("##elden_minimap_opcoes")
            .flags(
                WindowFlags::NO_DECORATION
                    | WindowFlags::NO_BACKGROUND
                    | WindowFlags::NO_SAVED_SETTINGS
                    | WindowFlags::NO_NAV
                    | WindowFlags::NO_MOVE
                    | WindowFlags::ALWAYS_AUTO_RESIZE,
            )
            .position([width / 2.0, height / 2.0], Condition::Always)
            .position_pivot([0.5, 0.5])
            .focused(focus)
            .build(|| {
                // A fonte global segue o tamanho do minimapa; o menu mantém o tamanho normal.
                ui.set_window_font_scale(font_scale);
                let panel = Panel {
                    title: "Elden Minimap",
                    entries,
                    selected,
                    footer: &footer,
                    scale,
                    alpha: 1.0,
                };
                let size = panel.measure(ui, config, visible);
                let origin = ui.cursor_screen_pos();
                let rects = {
                    let draw_list = ui.get_window_draw_list();
                    panel.draw(ui, &draw_list, origin, config, visible)
                };
                for row in &rects {
                    ui.set_cursor_screen_pos(row.min);
                    ui.invisible_button(
                        format!("##linha{}", row.index),
                        [row.max[0] - row.min[0], row.max[1] - row.min[1]],
                    );
                    if ui.is_item_hovered() {
                        hovered = Some(row.index);
                    }
                    if ui.is_item_clicked() {
                        clicked = Some((row.index, mouse_x < row.value_center));
                    }
                }
                ui.set_cursor_screen_pos(origin);
                ui.dummy(size);
            });

        // Mouse: passar por cima escolhe (só quando o mouse mexe, para não brigar com o controle).
        if let Some(index) = hovered {
            if mouse_moved || clicked.is_some() || wheel != 0.0 {
                self.menu_nav.selected = index;
            }
            if let Some(setting) = self.menu_nav.setting(entries) {
                if wheel != 0.0 {
                    events.push(NavEvent::Adjust(setting, wheel.signum(), false));
                }
            }
        }
        if let Some((index, left_side)) = clicked {
            self.menu_nav.selected = index;
            if let Some(setting) = self.menu_nav.setting(entries) {
                if setting.has_arrows() {
                    events.push(NavEvent::Adjust(setting, if left_side { -1.0 } else { 1.0 }, false));
                } else {
                    events.push(NavEvent::Activate(setting));
                }
            }
        }
        if self.apply_nav(events) {
            self.set_menu(false);
        }
    }

    fn update(&mut self, snapshot: &Snapshot) {
        self.last = Some(snapshot.clone());
        // Sem rotação a base volta para Norte para cima (a opção pode mudar ao vivo no menu).
        if self.config.rotate {
            if let Some(forward) = normalize(snapshot.camera_forward) {
                self.camera_forward = forward;
            }
            if let Some(right) = normalize(snapshot.camera_right) {
                self.camera_right = right;
            }
        } else {
            self.camera_forward = [0.0, 1.0];
            self.camera_right = [1.0, 0.0];
        }

        // hudhook leaks the staging buffer of every upload, so only re-center the window near
        // its edge instead of on every cell crossing.
        if let Some(map) = snapshot.map {
            let pixel = maptiles::map_pixel(snapshot.position);
            let fragments = if self.config.full_map {
                u32::MAX
            } else {
                snapshot.fragments
            };
            // A janela larga e o mapa inteiro só são carregados com o radar expandido aberto.
            for kind in WindowKind::ALL {
                if kind != WindowKind::Near && !self.big_map {
                    continue;
                }
                let slot = window_slot(kind);
                if kind == WindowKind::Whole {
                    // Sempre o mapa todo: só recarrega se mudar de mapa ou de fragmentos.
                    let wanted = (map, [0, 0], fragments);
                    if self.requested_windows[slot] != Some(wanted) {
                        self.loader.request(kind, wanted);
                        self.requested_windows[slot] = Some(wanted);
                    }
                    continue;
                }
                let margin = match kind {
                    WindowKind::Wide => WIDE_WINDOW_MARGIN,
                    _ => WINDOW_MARGIN,
                };
                let size = kind.meters();
                // A newly found fragment redraws the window in place.
                let reload = match self.requested_windows[slot] {
                    Some((requested_map, origin, shown)) if requested_map == map => {
                        shown != fragments
                            || (0..2).any(|axis| {
                                let offset = pixel[axis] - (origin[axis] * TILE as i32) as f32;
                                !(margin..size - margin).contains(&offset)
                            })
                    }
                    _ => true,
                };
                if reload {
                    let cell = pixel.map(|p| (p / TILE as f32).floor() as i32);
                    let half = (kind.tiles() / 2) as i32;
                    let wanted = (map, [cell[0] - half, cell[1] - half], fragments);
                    self.loader.request(kind, wanted);
                    self.requested_windows[slot] = Some(wanted);
                }
            }
        }

        if snapshot.space != self.trail_space {
            self.trail.clear();
            self.trail_space = snapshot.space;
        }
        if let Some(&last) = self.trail.back() {
            let distance = length([
                snapshot.position[0] - last[0],
                snapshot.position[1] - last[1],
            ]);
            if distance > TELEPORT_DISTANCE {
                self.trail.clear();
            } else if distance < TRAIL_SPACING {
                return;
            }
        }
        self.trail.push_back(snapshot.position);
        if self.trail.len() > TRAIL_LENGTH {
            self.trail.pop_front();
        }
    }

    /// Turns a horizontal world direction into a screen direction. The map turns with
    /// the camera: whatever the camera faces is up.
    fn to_screen(&self, [dx, dz]: [f32; 2]) -> [f32; 2] {
        let [rx, rz] = self.camera_right;
        let [fx, fz] = self.camera_forward;
        [dx * rx + dz * rz, -(dx * fx + dz * fz)]
    }

    /// The inverse of `to_screen`, since camera right and forward are orthonormal on the ground.
    fn to_world(&self, [sx, sy]: [f32; 2]) -> [f32; 2] {
        let [rx, rz] = self.camera_right;
        let [fx, fz] = self.camera_forward;
        [sx * rx - sy * fx, sx * rz - sy * fz]
    }

    /// Screen direction of a compass bearing, where 0 is north (+Z) and 90 is east (+X).
    fn bearing(&self, degrees: f32) -> [f32; 2] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        self.to_screen([sin, cos])
    }

    fn color(&self, [r, g, b]: [u8; 3], opacity: f32) -> ImColor32 {
        ImColor32::from_rgba(
            r,
            g,
            b,
            ((opacity * self.alpha * self.active_opacity).clamp(0.0, 1.0) * 255.0) as u8,
        )
    }

    /// Disc center, map radius, frame size and scale on the current screen.
    fn layout(&self, ui: &Ui) -> ([f32; 2], f32, f32, f32) {
        let [width, height] = ui.io().display_size;
        let screen_scale = height / 1080.0;
        let s = screen_scale * self.config.size;
        if self.big_map {
            // Radar expandido: centro da tela; ícones no mesmo tamanho do minimapa.
            let radius = height * self.config.big_map_size / 2.0;
            return ([width / 2.0, height / 2.0], radius, radius / FRAME_HOLE, s);
        }
        let radius = RADIUS * s;
        let frame_size = radius / FRAME_HOLE;
        let margin = self.config.margin * screen_scale;
        let near = margin + frame_size / 2.0;
        let (left, top) = match self.config.corner {
            Corner::TopRight => (false, true),
            Corner::TopLeft => (true, true),
            Corner::BottomRight => (false, false),
            Corner::BottomLeft => (true, false),
        };
        let center = [
            if left { near } else { width - near },
            if top { near } else { height - near },
        ];
        (center, radius, frame_size, s)
    }

    /// An empty frame, so players can tell the mod loaded but needs an update.
    fn draw_unsupported(&self, ui: &Ui) {
        let (center, radius, frame_size, s) = self.layout(ui);
        let draw_list = ui.get_foreground_draw_list();
        draw_list
            .add_circle(center, radius, self.color(BACKGROUND, 0.9))
            .filled(true)
            .num_segments(96)
            .build();
        let blink = 0.55 + 0.45 * (self.notice_time * 4.0).cos();
        for (line, dy) in [("precisa de", -8.0), ("atualização", 8.0)] {
            let at = [center[0], center[1] + dy * s];
            self.draw_text_centered(ui, &draw_list, at, self.color(PALE_GOLD, blink), line);
        }
        self.draw_frame(&draw_list, center, frame_size);
    }

    fn draw_frame(&self, draw_list: &DrawListMut, center: [f32; 2], frame_size: f32) {
        if let Some(frame) = self.frame {
            let half = frame_size / 2.0;
            draw_list
                .add_image(
                    frame,
                    [center[0] - half, center[1] - half],
                    [center[0] + half, center[1] + half],
                )
                .col(self.color([255, 255, 255], 1.0))
                .build();
        }
    }

    fn draw(&self, ui: &Ui, player: &Snapshot) {
        let (center, radius, frame_size, s) = self.layout(ui);
        let draw_list = ui.get_foreground_draw_list();

        let backdrop = if self.big_map { radius + 6.0 * s } else { frame_size * 0.47 };
        draw_list
            .add_circle(center, backdrop, self.color(BLACK, 0.35))
            .filled(true)
            .num_segments(96)
            .build();
        if !self.draw_map(&draw_list, player, center, radius) {
            draw_list
                .add_circle(center, radius, self.color(BACKGROUND, 0.9))
                .filled(true)
                .num_segments(96)
                .build();
        }
        // Darken toward the rim so the frame sits on the map instead of cutting it.
        for i in 0..4 {
            draw_list
                .add_circle(
                    center,
                    radius - (6.0 + i as f32 * 3.0) * s,
                    self.color(BLACK, 0.22 - i as f32 * 0.05),
                )
                .num_segments(96)
                .thickness(4.0 * s)
                .build();
        }

        if self.config.trail {
            self.draw_trail(&draw_list, player, center, radius, s);
        }
        self.draw_points(&draw_list, player, center, radius, s);
        if self.config.show_graces {
            self.draw_graces(&draw_list, player, center, radius, s);
        }
        if self.config.show_beacons {
            self.draw_beacons(ui, &draw_list, player, center, radius, s);
        }
        if self.config.coop_players {
            self.draw_coop(&draw_list, player, center, radius, s);
        }

        // Norte, Leste, Sul, Oeste.
        let letters = if self.config.compass {
            ["N", "L", "S", "O"].as_slice()
        } else {
            &[]
        };
        for (i, letter) in letters.iter().enumerate() {
            let direction = self.bearing(i as f32 * 90.0);
            let position = [
                center[0] + direction[0] * (radius - 14.0 * s),
                center[1] + direction[1] * (radius - 14.0 * s),
            ];
            draw_list
                .add_circle(position, 9.0 * s, self.color(BACKGROUND, 0.75))
                .filled(true)
                .build();
            let color = if i == 0 {
                self.color(BRIGHT_GOLD, 1.0)
            } else {
                self.color(PALE_GOLD, 0.9)
            };
            self.draw_text_centered(ui, &draw_list, position, color, letter);
        }

        self.draw_arrow(&draw_list, center, s);
        if self.big_map {
            // A moldura ornamentada ficaria enorme; no radar expandido vai um aro dourado.
            for (extra, thickness, opacity) in [(3.0, 5.0, 0.55), (0.0, 2.0, 0.95)] {
                draw_list
                    .add_circle(center, radius + extra * s, self.color(if extra > 0.0 { BLACK } else { PALE_GOLD }, opacity))
                    .num_segments(128)
                    .thickness(thickness * s)
                    .build();
            }
        } else {
            self.draw_frame(&draw_list, center, frame_size);
        }
        if self.big_map && !self.show_menu {
            let footer = [
                "Cima/Baixo: escolher".to_owned(),
                "Esquerda/Direita: mudar".to_owned(),
                format!("Segure {}: fechar", pad_combo_name(self.config.big_map_pad)),
            ];
            let panel = Panel {
                title: "Radar",
                entries: RADAR_PANEL,
                selected: self.radar_nav.selected,
                footer: &footer,
                scale: s,
                alpha: self.alpha,
            };
            let [panel_width, panel_height] = panel.measure(ui, &self.config, self.visible);
            // À direita do radar; à esquerda se não couber.
            let gap = 28.0 * s;
            let mut x = center[0] + radius + gap;
            if x + panel_width > ui.io().display_size[0] - 8.0 {
                x = center[0] - radius - gap - panel_width;
            }
            panel.draw(ui, &draw_list, [x, center[1] - panel_height / 2.0], &self.config, self.visible);
        }
    }

    /// A fan of wedges clips the texture to a circle and gives each rim vertex its own
    /// rotated UV. Returns false when there's no map for this spot.
    fn draw_map(
        &self,
        draw_list: &DrawListMut,
        player: &Snapshot,
        center: [f32; 2],
        radius: f32,
    ) -> bool {
        let Some(player_map) = player.map else {
            return false;
        };
        // Radar expandido: janela larga até 800 m, o mapa inteiro acima disso; enquanto a
        // certa carrega, usa a outra (e por último a do minimapa).
        let kinds: &[WindowKind] = if !self.big_map {
            &[WindowKind::Near]
        } else if self.active_zoom <= WIDE_MAX_ZOOM {
            &[WindowKind::Wide, WindowKind::Whole, WindowKind::Near]
        } else {
            &[WindowKind::Whole, WindowKind::Wide, WindowKind::Near]
        };
        let Some((kind, texture, origin)) = kinds.iter().find_map(|&kind| {
            let slot = window_slot(kind);
            match (self.map_textures[slot], self.map_windows[slot]) {
                (Some(texture), Some((map, origin))) if map == player_map => {
                    Some((kind, texture, origin))
                }
                _ => None,
            }
        }) else {
            return false;
        };
        let window_meters = kind.meters();
        let meters_per_pixel = self.active_zoom / radius;
        let player_pixel = maptiles::map_pixel(player.position);
        let uv = |screen_offset: [f32; 2]| {
            let world = self.to_world(screen_offset.map(|d| d * meters_per_pixel));
            let x = player_pixel[0] + world[0] - (origin[0] * TILE as i32) as f32;
            let y = player_pixel[1] + world[1] - (origin[1] * TILE as i32) as f32;
            [x / window_meters, 1.0 - y / window_meters]
        };
        let center_uv = uv([0.0, 0.0]);
        // A window from somewhere else would draw the wrong place until the new one arrives.
        if !center_uv.iter().all(|c| (0.0..=1.0).contains(c)) {
            return false;
        }
        let tint = self.color([236, 226, 210], 1.0);
        for i in 0..DISC_SEGMENTS {
            let rim = |k: usize| {
                let (sin, cos) = (k as f32 / DISC_SEGMENTS as f32 * TAU).sin_cos();
                [cos * radius, sin * radius]
            };
            let (a, b) = (rim(i), rim(i + 1));
            let (pa, pb) = (
                [center[0] + a[0], center[1] + a[1]],
                [center[0] + b[0], center[1] + b[1]],
            );
            draw_list
                .add_image_quad(texture, center, pa, pb, pb)
                .uv(center_uv, uv(a), uv(b), uv(b))
                .col(tint)
                .build();
        }
        true
    }

    fn draw_trail(
        &self,
        draw_list: &DrawListMut,
        player: &Snapshot,
        center: [f32; 2],
        radius: f32,
        s: f32,
    ) {
        let pixels_per_meter = radius / self.active_zoom;
        let limit = radius - 6.0 * s;
        let project = |point: [f32; 2]| {
            let d = self.to_screen([point[0] - player.position[0], point[1] - player.position[1]]);
            [
                center[0] + d[0] * pixels_per_meter,
                center[1] + d[1] * pixels_per_meter,
            ]
        };
        let inside = |p: [f32; 2]| length([p[0] - center[0], p[1] - center[1]]) < limit;

        let points: Vec<[f32; 2]> = self
            .trail
            .iter()
            .map(|&p| project(p))
            .chain([center])
            .collect();
        for (i, segment) in points.windows(2).enumerate() {
            if !inside(segment[0]) || !inside(segment[1]) {
                continue;
            }
            let age = (i + 1) as f32 / (points.len() - 1) as f32;
            draw_list
                .add_line(
                    segment[0],
                    segment[1],
                    self.color([255, 236, 190], 0.10 + 0.55 * age),
                )
                .thickness(2.0 * s)
                .build();
        }
    }

    /// Dimmed once the game marks them done.
    fn draw_points(
        &self,
        draw_list: &DrawListMut,
        player: &Snapshot,
        center: [f32; 2],
        radius: f32,
        s: f32,
    ) {
        let pixels_per_meter = radius / self.active_zoom;
        for point in &player.points {
            let shown = match point.kind {
                PointKind::Item => self.config.show_items,
                PointKind::Boss => self.config.show_bosses,
                PointKind::Npc | PointKind::Invasion => self.config.show_npcs,
                PointKind::Landmark => self.config.show_landmarks,
                // Graça ainda não descoberta, mostrada pelo mapa do jogo.
                PointKind::Grace => self.config.show_graces,
            };
            if !shown {
                continue;
            }
            let d = self.to_screen([
                point.position[0] - player.position[0],
                point.position[1] - player.position[1],
            ]);
            if length(d) * pixels_per_meter > radius - 8.0 * s {
                continue;
            }
            let at = [
                center[0] + d[0] * pixels_per_meter,
                center[1] + d[1] * pixels_per_meter,
            ];
            let opacity = if point.cleared { 0.45 } else { 1.0 };
            let icon = match point.mfg_icon {
                Some(MfgIcon::Bundled(cell)) => self.mfg_icons.map(|texture| {
                    let (column, row) = (cell % MFG_ICON_COLUMNS, cell / MFG_ICON_COLUMNS);
                    let uv = |column: u16, row: u16| {
                        [
                            f32::from(column) / f32::from(MFG_ICON_COLUMNS),
                            f32::from(row) / f32::from(MFG_ICON_ROWS),
                        ]
                    };
                    (
                        texture,
                        uv(column, row),
                        uv(column + 1, row + 1),
                        [7.0, 7.0],
                    )
                }),
                Some(MfgIcon::Api(id)) => self.mfg_api_icons.as_ref().and_then(|atlas| {
                    let cell = atlas.cells.get(&id)?;
                    Some((atlas.texture, cell.uv_min, cell.uv_max, cell.half))
                }),
                None => None,
            };
            if let Some((texture, uv_min, uv_max, half)) = icon {
                let half = [half[0] * s, half[1] * s];
                draw_list
                    .add_image(
                        texture,
                        [at[0] - half[0], at[1] - half[1]],
                        [at[0] + half[0], at[1] + half[1]],
                    )
                    .uv_min(uv_min)
                    .uv_max(uv_max)
                    .col(self.color([255, 255, 255], opacity))
                    .build();
                continue;
            }
            let outline = self.color(BLACK, 0.8 * opacity);
            let dot = |r: f32, rgb: [u8; 3]| {
                draw_list
                    .add_circle(at, (r + 1.2) * s, outline)
                    .filled(true)
                    .build();
                draw_list
                    .add_circle(at, r * s, self.color(rgb, opacity))
                    .filled(true)
                    .build();
            };
            match point.kind {
                PointKind::Item => dot(2.4, [236, 190, 96]),
                PointKind::Npc => dot(3.0, [150, 196, 240]),
                PointKind::Invasion => dot(3.0, [214, 64, 52]),
                PointKind::Landmark => {
                    let r = 4.5 * s;
                    let diamond = vec![
                        [at[0], at[1] - r],
                        [at[0] + r, at[1]],
                        [at[0], at[1] + r],
                        [at[0] - r, at[1]],
                    ];
                    draw_list
                        .add_polyline(diamond.clone(), self.color([214, 190, 140], 0.85 * opacity))
                        .filled(true)
                        .build();
                    draw_list
                        .add_polyline([diamond.as_slice(), &diamond[..1]].concat(), outline)
                        .thickness(1.2 * s)
                        .build();
                }
                PointKind::Boss => {
                    let rgb = if point.cleared {
                        [150, 150, 150]
                    } else {
                        [200, 40, 36]
                    };
                    dot(4.0, [30, 10, 8]);
                    draw_list
                        .add_circle(at, 4.0 * s, self.color(rgb, opacity))
                        .thickness(1.8 * s)
                        .build();
                    draw_list
                        .add_circle(at, 1.6 * s, self.color(rgb, opacity))
                        .filled(true)
                        .build();
                }
                PointKind::Grace => {
                    draw_list
                        .add_circle(at, 4.5 * s, self.color([255, 222, 150], 0.8 * opacity))
                        .thickness(1.4 * s)
                        .build();
                }
            }
        }
    }

    /// Beacons out of range sit on the rim, pointing the way.
    fn draw_beacons(
        &self,
        ui: &Ui,
        draw_list: &DrawListMut,
        player: &Snapshot,
        center: [f32; 2],
        radius: f32,
        s: f32,
    ) {
        let Some(texture) = self.beacon else {
            return;
        };
        let pixels_per_meter = radius / self.active_zoom;
        let rim = radius - 18.0 * s;
        for beacon in &player.beacons {
            let d = self.to_screen([
                beacon.position[0] - player.position[0],
                beacon.position[1] - player.position[1],
            ]);
            let mut offset = [d[0] * pixels_per_meter, d[1] * pixels_per_meter];
            let distance = length(offset);
            let inside = distance <= rim;
            if !inside {
                offset = [offset[0] / distance * rim, offset[1] / distance * rim];
            }
            let at = [center[0] + offset[0], center[1] + offset[1]];
            let half = if inside { 13.0 } else { 10.0 } * s;
            let opacity = if inside { 1.0 } else { 0.8 };
            draw_list
                .add_image(
                    texture,
                    [at[0] - half, at[1] - half],
                    [at[0] + half, at[1] + half],
                )
                .col(self.color([255, 255, 255], opacity))
                .build();
            // Too small for a digit inside, so it goes beside it like on the game's compass.
            let number = beacon.number.to_string();
            let label = [at[0] + half * 0.85, at[1] + half * 0.35];
            self.draw_text_centered(
                ui,
                draw_list,
                label,
                self.color([255, 244, 220], opacity),
                &number,
            );
        }
    }

    /// Pale blue arrows facing where the partner faces, held on the rim when out of range.
    fn draw_coop(
        &self,
        draw_list: &DrawListMut,
        player: &Snapshot,
        center: [f32; 2],
        radius: f32,
        s: f32,
    ) {
        let pixels_per_meter = radius / self.active_zoom;
        let rim = radius - 12.0 * s;
        for partner in &player.coop {
            let d = self.to_screen([
                partner.position[0] - player.position[0],
                partner.position[1] - player.position[1],
            ]);
            let mut offset = [d[0] * pixels_per_meter, d[1] * pixels_per_meter];
            let distance = length(offset);
            let inside = distance <= rim;
            if !inside {
                offset = [offset[0] / distance * rim, offset[1] / distance * rim];
            }
            let at = [center[0] + offset[0], center[1] + offset[1]];
            let Some(forward) = normalize(self.to_screen(partner.facing)) else {
                continue;
            };
            let right = [-forward[1], forward[0]];
            let size = if inside { 7.0 } else { 5.5 } * s;
            let point = |f: f32, r: f32| {
                [
                    at[0] + (forward[0] * f + right[0] * r) * size,
                    at[1] + (forward[1] * f + right[1] * r) * size,
                ]
            };
            let (tip, left, back, right) = (
                point(1.0, 0.0),
                point(-0.7, -0.75),
                point(-0.35, 0.0),
                point(-0.7, 0.75),
            );
            let opacity = if inside { 1.0 } else { 0.8 };
            let fill = self.color([130, 200, 255], opacity);
            draw_list
                .add_triangle(tip, left, back, fill)
                .filled(true)
                .build();
            draw_list
                .add_triangle(tip, back, right, fill)
                .filled(true)
                .build();
            draw_list
                .add_polyline(
                    vec![tip, left, back, right, tip],
                    self.color(BLACK, 0.85 * opacity),
                )
                .thickness(1.2 * s)
                .build();
        }
    }

    /// A glowing golden point, like the grace icons on the world map.
    fn draw_graces(
        &self,
        draw_list: &DrawListMut,
        player: &Snapshot,
        center: [f32; 2],
        radius: f32,
        s: f32,
    ) {
        let pixels_per_meter = radius / self.active_zoom;
        for grace in &player.graces {
            let d = self.to_screen([grace[0] - player.position[0], grace[1] - player.position[1]]);
            if length(d) * pixels_per_meter > radius - 10.0 * s {
                continue;
            }
            let at = [
                center[0] + d[0] * pixels_per_meter,
                center[1] + d[1] * pixels_per_meter,
            ];
            let circle = |r: f32, color: ImColor32| {
                draw_list.add_circle(at, r * s, color).filled(true).build();
            };
            circle(10.0, self.color([255, 210, 110], 0.12));
            circle(6.5, self.color([255, 214, 120], 0.25));
            draw_list
                .add_circle(at, 4.5 * s, self.color([255, 232, 170], 0.95))
                .thickness(1.6 * s)
                .build();
            circle(2.2, self.color([255, 248, 222], 1.0));
        }
    }

    fn draw_arrow(&self, draw_list: &DrawListMut, center: [f32; 2], s: f32) {
        let Some(arrow) = self.arrow else {
            return;
        };
        let (sin, cos) = self.facing_yaw.unwrap_or(0.0).sin_cos();
        let forward = self.to_screen([sin, cos]);
        let right = [-forward[1], forward[0]];
        let size = 30.0 * s;
        // Image corners, placed around the pivot with the image's up along `forward`.
        let corner = |u: f32, v: f32| {
            let (x, y) = ((u - ARROW_PIVOT[0]) * size, (v - ARROW_PIVOT[1]) * size);
            [
                center[0] + right[0] * x - forward[0] * y,
                center[1] + right[1] * x - forward[1] * y,
            ]
        };
        draw_list
            .add_image_quad(
                arrow,
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            )
            .col(self.color([255, 255, 255], 1.0))
            .build();
    }

    fn draw_text_centered(
        &self,
        ui: &Ui,
        draw_list: &DrawListMut,
        center: [f32; 2],
        color: ImColor32,
        text: &str,
    ) {
        let [w, h] = ui.calc_text_size(text);
        let x = (center[0] - w * 0.5).round();
        let y = (center[1] - h * 0.5).round();
        draw_list.add_text([x + 1.0, y + 1.0], self.color(BLACK, 0.8), text);
        draw_list.add_text([x, y], color, text);
    }
}

/// Normal gameplay: no menu changing the HUD and no fade covering the screen.
fn in_control(snapshot: &Snapshot) -> bool {
    snapshot.hud_visible && snapshot.fade < 0.05
}

/// Map for Goblins' icons from its map API, packed into one texture.
struct IconAtlas {
    texture: TextureId,
    cells: HashMap<u32, IconCell>,
}

struct IconCell {
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    /// Half the drawn size at 1080p. Icons are cropped tight, so smaller art stays smaller.
    half: [f32; 2],
}

impl IconAtlas {
    /// Map for Goblins draws its icons from 96px art.
    const CELL: usize = 96;
    const COLUMNS: usize = 16;

    fn load(render_context: &mut dyn RenderContext) -> Option<Self> {
        let icons: Vec<_> = crate::mfg::icons()
            .into_iter()
            .filter(|icon| icon.width <= Self::CELL && icon.height <= Self::CELL)
            .collect();
        if icons.is_empty() {
            return None;
        }
        let width = Self::CELL * Self::COLUMNS;
        let height = Self::CELL * icons.len().div_ceil(Self::COLUMNS);
        let mut rgba = vec![0u8; width * height * 4];
        let mut cells = HashMap::new();
        for (i, icon) in icons.iter().enumerate() {
            let (x, y) = (
                i % Self::COLUMNS * Self::CELL,
                i / Self::COLUMNS * Self::CELL,
            );
            for row in 0..icon.height {
                let at = ((y + row) * width + x) * 4;
                rgba[at..at + icon.width * 4]
                    .copy_from_slice(&icon.rgba[row * icon.width * 4..(row + 1) * icon.width * 4]);
            }
            let uv = |px: usize, py: usize| [px as f32 / width as f32, py as f32 / height as f32];
            cells.insert(
                icon.source_icon_id,
                IconCell {
                    uv_min: uv(x, y),
                    uv_max: uv(x + icon.width, y + icon.height),
                    half: [
                        8.0 * icon.width as f32 / Self::CELL as f32,
                        8.0 * icon.height as f32 / Self::CELL as f32,
                    ],
                },
            );
        }
        let texture = render_context
            .load_texture(&rgba, width as u32, height as u32)
            .ok()?;
        Some(Self { texture, cells })
    }
}

fn load_png(render_context: &mut dyn RenderContext, bytes: &[u8]) -> Option<TextureId> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut rgba).ok()?;
    render_context
        .load_texture(&rgba[..info.buffer_size()], info.width, info.height)
        .ok()
}

/// Índice de cada tipo de janela nos vetores de texturas.
fn window_slot(kind: WindowKind) -> usize {
    kind.index()
}

/// Envia o estado do controle ao ImGui (como faz o backend oficial do Win32).
fn feed_gamepad(io: &mut Io, pad: &Gamepad) {
    for (mask, key) in PAD_KEYS {
        io.add_key_event(key, pad.buttons & mask != 0);
    }
    let trigger = |value: u8| value > 30;
    io.add_key_event(Key::GamepadL2, trigger(pad.left_trigger));
    io.add_key_event(Key::GamepadR2, trigger(pad.right_trigger));

    // Analógicos: valor de 0 a 1 depois da zona morta, por direção.
    let axis = |value: i16| {
        let v = f32::from(value);
        if v.abs() < STICK_DEADZONE {
            0.0
        } else {
            ((v.abs() - STICK_DEADZONE) / (32767.0 - STICK_DEADZONE)).min(1.0) * v.signum()
        }
    };
    let mut analog = |key: Key, value: f32| io.add_key_analog_event(key, value > 0.1, value.max(0.0));
    let (lx, ly) = (axis(pad.thumb_lx), axis(pad.thumb_ly));
    let (rx, ry) = (axis(pad.thumb_rx), axis(pad.thumb_ry));
    analog(Key::GamepadLStickLeft, -lx);
    analog(Key::GamepadLStickRight, lx);
    analog(Key::GamepadLStickUp, ly);
    analog(Key::GamepadLStickDown, -ly);
    analog(Key::GamepadRStickLeft, -rx);
    analog(Key::GamepadRStickRight, rx);
    analog(Key::GamepadRStickUp, ry);
    analog(Key::GamepadRStickDown, -ry);
}

fn length([x, y]: [f32; 2]) -> f32 {
    (x * x + y * y).sqrt()
}

/// Wraps an angle difference into [-PI, PI) so easing takes the short way around.
fn wrap_angle(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn normalize(v: [f32; 2]) -> Option<[f32; 2]> {
    let l = length(v);
    (l > 1e-3).then(|| [v[0] / l, v[1] / l])
}
