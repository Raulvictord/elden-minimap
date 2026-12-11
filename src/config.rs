//! Opções em `minimap.ini`, ao lado da DLL. Lidas na inicialização e regravadas pelo
//! menu de opções do jogo (tecla `menu_key`, INSERT por padrão).

use std::path::{Path, PathBuf};

use hudhook::imgui::Key;

/// Níveis do atalho de zoom (metros do centro até a borda).
pub const ZOOM_PRESETS: [f32; 3] = [40.0, 80.0, 160.0];
/// Limites do zoom contínuo. O máximo também define a margem da janela de tiles carregada.
pub const ZOOM_MIN: f32 = 20.0;
pub const ZOOM_MAX: f32 = 160.0;
/// Limites do zoom do radar expandido (metros do centro até a borda).
pub const BIG_ZOOM_MIN: f32 = 200.0;
/// 8 km de raio: o mapa inteiro (~10,5 km de lado) cabe de qualquer ponto central.
pub const BIG_ZOOM_MAX: f32 = 8000.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Corner {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

impl Corner {
    pub const ALL: [Corner; 4] =
        [Corner::TopRight, Corner::TopLeft, Corner::BottomRight, Corner::BottomLeft];

    pub fn ini_name(self) -> &'static str {
        match self {
            Corner::TopRight => "top_right",
            Corner::TopLeft => "top_left",
            Corner::BottomRight => "bottom_right",
            Corner::BottomLeft => "bottom_left",
        }
    }
}

#[derive(Clone)]
pub struct Config {
    pub trail: bool,
    pub rotate: bool,
    pub compass: bool,
    pub full_map: bool,
    pub coop_players: bool,
    pub hide_in_boss_fights: bool,
    pub hide_in_caves: bool,
    pub size: f32,
    pub margin: f32,
    pub corner: Corner,
    /// Transparência geral do minimapa, de 0.2 a 1.0.
    pub opacity: f32,
    /// Metros do centro até a borda.
    pub zoom: f32,
    pub show_items: bool,
    pub show_bosses: bool,
    pub show_npcs: bool,
    pub show_landmarks: bool,
    pub show_graces: bool,
    pub show_beacons: bool,
    pub toggle_key: Option<Key>,
    pub zoom_key: Option<Key>,
    pub menu_key: Option<Key>,
    /// Botões do controle (máscara XInput) que, segurados juntos, abrem/fecham o menu. 0 = desligado.
    pub menu_pad: u16,
    /// Radar expandido: tecla, combinação do controle, zoom, opacidade e tamanho
    /// (diâmetro como fração da altura da tela).
    pub big_map_key: Option<Key>,
    pub big_map_pad: u16,
    pub big_map_zoom: f32,
    pub big_map_opacity: f32,
    pub big_map_size: f32,
}

/// Nomes aceitos em `menu_pad` e a máscara XInput de cada botão.
pub const PAD_BUTTONS: [(&str, u16); 14] = [
    ("Up", 0x0001),
    ("Down", 0x0002),
    ("Left", 0x0004),
    ("Right", 0x0008),
    ("Start", 0x0010),
    ("Back", 0x0020),
    ("L3", 0x0040),
    ("R3", 0x0080),
    ("LB", 0x0100),
    ("RB", 0x0200),
    ("A", 0x1000),
    ("B", 0x2000),
    ("X", 0x4000),
    ("Y", 0x8000),
];

pub fn pad_combo_name(mask: u16) -> String {
    if mask == 0 {
        return "none".to_owned();
    }
    PAD_BUTTONS
        .iter()
        .filter(|(_, bit)| mask & bit != 0)
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join("+")
}

fn set_pad_combo(setting: &mut u16, value: &str) {
    if value.eq_ignore_ascii_case("none") {
        *setting = 0;
        return;
    }
    let mut mask = 0;
    for part in value.split('+').map(str::trim) {
        match PAD_BUTTONS.iter().find(|(name, _)| name.eq_ignore_ascii_case(part)) {
            Some((_, bit)) => mask |= bit,
            // Nome desconhecido: mantém o valor anterior.
            None => return,
        }
    }
    *setting = mask;
}

impl Default for Config {
    fn default() -> Self {
        Self {
            trail: true,
            rotate: true,
            compass: true,
            full_map: true,
            coop_players: true,
            hide_in_boss_fights: false,
            hide_in_caves: true,
            size: 1.0,
            margin: 24.0,
            corner: Corner::TopRight,
            opacity: 1.0,
            zoom: 80.0,
            show_items: true,
            show_bosses: true,
            show_npcs: true,
            show_landmarks: true,
            show_graces: true,
            show_beacons: true,
            toggle_key: Some(Key::F7),
            zoom_key: Some(Key::F8),
            menu_key: Some(Key::Insert),
            // Segurar L3 (o toque curto continua agachando).
            menu_pad: 0x0040,
            big_map_key: Some(Key::F6),
            // Segurar R3 (o toque curto continua travando a mira).
            big_map_pad: 0x0080,
            big_map_zoom: 400.0,
            big_map_opacity: 0.75,
            big_map_size: 0.8,
        }
    }
}

impl Config {
    /// Grava o arquivo padrão na primeira execução, para haver algo a editar.
    pub fn load(path: &Path) -> Self {
        let mut config = Self::default();
        let Ok(text) = std::fs::read_to_string(path) else {
            let _ = config.save(path);
            return config;
        };
        for line in text.lines().map(str::trim) {
            if line.starts_with([';', '#']) {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.split([';', '#']).next().unwrap_or_default().trim();
            let c = &mut config;
            match key.trim().to_ascii_lowercase().as_str() {
                "trail" => set_bool(&mut c.trail, value),
                "rotate" => set_bool(&mut c.rotate, value),
                "compass" => set_bool(&mut c.compass, value),
                "full_map" => set_bool(&mut c.full_map, value),
                "coop_players" => set_bool(&mut c.coop_players, value),
                "hide_in_boss_fights" => set_bool(&mut c.hide_in_boss_fights, value),
                "hide_in_caves" => set_bool(&mut c.hide_in_caves, value),
                "size" => set_number(&mut c.size, value, 0.5..=2.5),
                "margin" => set_number(&mut c.margin, value, 0.0..=1000.0),
                "corner" => {
                    if let Some(corner) = Corner::ALL
                        .into_iter()
                        .find(|corner| corner.ini_name().eq_ignore_ascii_case(value))
                    {
                        c.corner = corner;
                    }
                }
                "opacity" => set_number(&mut c.opacity, value, 0.2..=1.0),
                "zoom" => set_number(&mut c.zoom, value, ZOOM_MIN..=ZOOM_MAX),
                "show_items" => set_bool(&mut c.show_items, value),
                "show_bosses" => set_bool(&mut c.show_bosses, value),
                "show_npcs" => set_bool(&mut c.show_npcs, value),
                "show_landmarks" => set_bool(&mut c.show_landmarks, value),
                "show_graces" => set_bool(&mut c.show_graces, value),
                "show_beacons" => set_bool(&mut c.show_beacons, value),
                "toggle_key" => set_key(&mut c.toggle_key, value),
                "zoom_key" => set_key(&mut c.zoom_key, value),
                "menu_key" => set_key(&mut c.menu_key, value),
                "menu_pad" => set_pad_combo(&mut c.menu_pad, value),
                "big_map_key" => set_key(&mut c.big_map_key, value),
                "big_map_pad" => set_pad_combo(&mut c.big_map_pad, value),
                "big_map_zoom" => set_number(&mut c.big_map_zoom, value, BIG_ZOOM_MIN..=BIG_ZOOM_MAX),
                "big_map_opacity" => set_number(&mut c.big_map_opacity, value, 0.2..=1.0),
                "big_map_size" => set_number(&mut c.big_map_size, value, 0.4..=0.95),
                _ => {}
            }
        }
        config
    }

    /// Regrava o ini inteiro com os valores atuais (os comentários são regenerados).
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let key = |key: Option<Key>| match key {
            Some(key) => format!("{key:?}"),
            None => "none".to_owned(),
        };
        let text = format!(
            "\
; Opções do Elden Minimap. Também podem ser mudadas no jogo, no menu da tecla menu_key.

; Desenhar o caminho percorrido (true / false).
trail = {trail}

; Girar o mapa com a câmera. false mantém o Norte para cima.
rotate = {rotate}

; Mostrar as letras N / L / S / O.
compass = {compass}

; Mostrar o mapa inteiro. false mostra só o que seus fragmentos de mapa revelam.
full_map = {full_map}

; Mostrar parceiros de co-op (inclusive Seamless Co-op).
coop_players = {coop_players}

; Esconder o minimapa enquanto houver barra de vida de chefe na tela.
hide_in_boss_fights = {hide_in_boss_fights}

; Esconder em catacumbas, cavernas, túneis, prisões e forjas (não têm mapa próprio).
hide_in_caves = {hide_in_caves}

; Tamanho do minimapa, 1.0 é o padrão. De 0.5 a 2.5.
size = {size}

; Canto da tela: top_right, top_left, bottom_right ou bottom_left.
corner = {corner}

; Distância do canto, em pixels a 1080p.
margin = {margin}

; Opacidade geral, de 0.2 a 1.0.
opacity = {opacity}

; Zoom: metros do centro até a borda, de {zmin} a {zmax}.
zoom = {zoom}

; Marcadores (true / false).
show_items = {show_items}
show_bosses = {show_bosses}
show_npcs = {show_npcs}
show_landmarks = {show_landmarks}
show_graces = {show_graces}
show_beacons = {show_beacons}

; Teclas: F1-F12, A-Z, 0-9, Insert, Delete, Home, End, PageUp, PageDown, Keypad0-Keypad9,
; ou none para desligar a tecla.
toggle_key = {toggle_key}
zoom_key = {zoom_key}
menu_key = {menu_key}

; Controle: botão (ou botões juntos) segurado por meio segundo para abrir/fechar o menu.
; Com um botão só, o toque curto continua indo para o jogo (ex.: L3 agacha).
; Nomes: A, B, X, Y, LB, RB, L3, R3, Back, Start, Up, Down, Left, Right (unidos por +), ou none.
; No menu: direcional/analógico navega, A confirma, B volta, Start fecha.
menu_pad = {menu_pad}

; Radar expandido: o minimapa grande no centro da tela, sem parar o jogo.
; Tecla e combinação do controle (segurada por meio segundo) para abrir/fechar.
big_map_key = {big_map_key}
big_map_pad = {big_map_pad}
; Zoom em metros do centro até a borda, de {bzmin} a {bzmax}.
big_map_zoom = {big_map_zoom}
; Opacidade de 0.2 a 1.0 e diâmetro como fração da altura da tela (0.4 a 0.95).
big_map_opacity = {big_map_opacity}
big_map_size = {big_map_size}
",
            trail = self.trail,
            rotate = self.rotate,
            compass = self.compass,
            full_map = self.full_map,
            coop_players = self.coop_players,
            hide_in_boss_fights = self.hide_in_boss_fights,
            hide_in_caves = self.hide_in_caves,
            size = round2(self.size),
            corner = self.corner.ini_name(),
            margin = self.margin.round(),
            opacity = round2(self.opacity),
            zmin = ZOOM_MIN,
            zmax = ZOOM_MAX,
            zoom = self.zoom.round(),
            show_items = self.show_items,
            show_bosses = self.show_bosses,
            show_npcs = self.show_npcs,
            show_landmarks = self.show_landmarks,
            show_graces = self.show_graces,
            show_beacons = self.show_beacons,
            toggle_key = key(self.toggle_key),
            zoom_key = key(self.zoom_key),
            menu_key = key(self.menu_key),
            menu_pad = pad_combo_name(self.menu_pad),
            big_map_key = key(self.big_map_key),
            big_map_pad = pad_combo_name(self.big_map_pad),
            bzmin = BIG_ZOOM_MIN,
            bzmax = BIG_ZOOM_MAX,
            big_map_zoom = self.big_map_zoom.round(),
            big_map_opacity = round2(self.big_map_opacity),
            big_map_size = round2(self.big_map_size),
        );
        std::fs::write(path, text)
    }

    /// Próximo nível do atalho de zoom depois do zoom atual (volta ao primeiro no fim).
    pub fn next_zoom_preset(&self) -> f32 {
        ZOOM_PRESETS
            .into_iter()
            .find(|&preset| preset > self.zoom + 0.5)
            .unwrap_or(ZOOM_PRESETS[0])
    }
}

/// Caminho do ini, ao lado da DLL.
pub fn ini_path(dll: &Path) -> PathBuf {
    dll.with_file_name("minimap.ini")
}

fn round2(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

// Valores que não fazem sentido mantêm o padrão.

fn set_bool(setting: &mut bool, value: &str) {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" | "sim" => *setting = true,
        "false" | "0" | "no" | "off" | "nao" | "não" => *setting = false,
        _ => {}
    }
}

fn set_number(setting: &mut f32, value: &str, range: std::ops::RangeInclusive<f32>) {
    if let Ok(number) = value.parse::<f32>() {
        *setting = number.clamp(*range.start(), *range.end());
    }
}

/// Nomes de tecla como o imgui escreve; dígitos podem vir sozinhos.
fn set_key(setting: &mut Option<Key>, value: &str) {
    if value.eq_ignore_ascii_case("none") {
        *setting = None;
        return;
    }
    let name = if value.len() == 1 && value.as_bytes()[0].is_ascii_digit() {
        format!("Alpha{value}")
    } else {
        value.to_owned()
    };
    if let Some(key) = Key::VARIANTS
        .into_iter()
        .find(|key| format!("{key:?}").eq_ignore_ascii_case(&name))
    {
        *setting = Some(key);
    }
}
