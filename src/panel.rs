//! Painéis de opções desenhados no estilo do jogo (fundo escuro, borda e texto dourados).
//! Usado pelo painel ao lado do radar expandido e pelo menu de opções (L3 / INSERT).
//!
//! Cada linha é uma `Setting`. Esquerda/direita mudam o valor (números aumentam/diminuem,
//! opções de ligar/desligar alternam), cima/baixo escolhem a linha, A / Enter / clique
//! confirmam.

use hudhook::imgui::{DrawListMut, ImColor32, Ui};

use crate::config::{BIG_ZOOM_MAX, BIG_ZOOM_MIN, Config, Corner, ZOOM_MAX, ZOOM_MIN};

const BACKGROUND: [u8; 3] = [24, 20, 15];
const PALE_GOLD: [u8; 3] = [214, 196, 150];
const BRIGHT_GOLD: [u8; 3] = [255, 222, 150];
const BLACK: [u8; 3] = [0, 0, 0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setting {
    Visible,
    Rotate,
    Compass,
    FullMap,
    Trail,
    Zoom,
    Size,
    Opacity,
    Corner,
    Margin,
    BigZoom,
    BigSize,
    BigOpacity,
    Items,
    Bosses,
    Npcs,
    Landmarks,
    Graces,
    Beacons,
    Coop,
    HideInBossFights,
    HideInCaves,
    Reset,
    Close,
}

pub enum Entry {
    /// Título de seção (texto vazio = só um espaço).
    Header(&'static str),
    Item(Setting),
}

use Entry::{Header, Item};

pub const RADAR_PANEL: &[Entry] = &[
    Item(Setting::BigSize),
    Item(Setting::BigZoom),
    Item(Setting::BigOpacity),
    Item(Setting::Rotate),
    Item(Setting::Items),
    Item(Setting::Bosses),
    Item(Setting::Npcs),
    Item(Setting::Landmarks),
    Item(Setting::Graces),
    Item(Setting::Beacons),
    Item(Setting::Trail),
    Item(Setting::Coop),
];

pub const OPTIONS_MENU: &[Entry] = &[
    Header("Minimapa"),
    Item(Setting::Visible),
    Item(Setting::Rotate),
    Item(Setting::Compass),
    Item(Setting::FullMap),
    Item(Setting::Trail),
    Item(Setting::Zoom),
    Item(Setting::Size),
    Item(Setting::Opacity),
    Item(Setting::Corner),
    Item(Setting::Margin),
    Header("Radar grande"),
    Item(Setting::BigZoom),
    Item(Setting::BigSize),
    Item(Setting::BigOpacity),
    Header("Marcadores"),
    Item(Setting::Items),
    Item(Setting::Bosses),
    Item(Setting::Npcs),
    Item(Setting::Landmarks),
    Item(Setting::Graces),
    Item(Setting::Beacons),
    Item(Setting::Coop),
    Header("Esconder automaticamente"),
    Item(Setting::HideInBossFights),
    Item(Setting::HideInCaves),
    Header(""),
    Item(Setting::Reset),
    Item(Setting::Close),
];

/// O que as opções podem mudar: o config e a visibilidade do minimapa (que não vai para o ini).
pub struct Values<'a> {
    pub config: &'a mut Config,
    pub visible: &'a mut bool,
}

impl Setting {
    pub fn label(self) -> &'static str {
        match self {
            Setting::Visible => "Mostrar minimapa",
            Setting::Rotate => "Girar com a câmera",
            Setting::Compass => "Rosa dos ventos",
            Setting::FullMap => "Mapa completo",
            Setting::Trail => "Rastro",
            Setting::Zoom => "Zoom",
            Setting::Size => "Tamanho",
            Setting::Opacity => "Opacidade",
            Setting::Corner => "Canto",
            Setting::Margin => "Distância do canto",
            Setting::BigZoom => "Zoom",
            Setting::BigSize => "Tamanho",
            Setting::BigOpacity => "Opacidade",
            Setting::Items => "Itens",
            Setting::Bosses => "Chefes",
            Setting::Npcs => "NPCs / invasões",
            Setting::Landmarks => "Locais",
            Setting::Graces => "Graças",
            Setting::Beacons => "Sinalizadores",
            Setting::Coop => "Co-op",
            Setting::HideInBossFights => "Em lutas contra chefes",
            Setting::HideInCaves => "Em cavernas e catacumbas",
            Setting::Reset => "Restaurar padrões",
            Setting::Close => "Fechar",
        }
    }

    /// Texto do valor; `None` para ações (Restaurar, Fechar).
    pub fn value(self, config: &Config, visible: bool) -> Option<String> {
        let on = |value: bool| Some(if value { "Sim" } else { "Não" }.to_owned());
        let percent = |value: f32| Some(format!("{:.0}%", value * 100.0));
        match self {
            Setting::Visible => on(visible),
            Setting::Rotate => on(config.rotate),
            Setting::Compass => on(config.compass),
            Setting::FullMap => on(config.full_map),
            Setting::Trail => on(config.trail),
            Setting::Zoom => Some(format!("{:.0} m", config.zoom)),
            Setting::Size => Some(format!("{:.1}x", config.size)),
            Setting::Opacity => percent(config.opacity),
            Setting::Corner => Some(
                match config.corner {
                    Corner::TopRight => "Sup. direito",
                    Corner::TopLeft => "Sup. esquerdo",
                    Corner::BottomRight => "Inf. direito",
                    Corner::BottomLeft => "Inf. esquerdo",
                }
                .to_owned(),
            ),
            Setting::Margin => Some(format!("{:.0} px", config.margin)),
            Setting::BigZoom => Some(distance(config.big_map_zoom)),
            Setting::BigSize => percent(config.big_map_size),
            Setting::BigOpacity => percent(config.big_map_opacity),
            Setting::Items => on(config.show_items),
            Setting::Bosses => on(config.show_bosses),
            Setting::Npcs => on(config.show_npcs),
            Setting::Landmarks => on(config.show_landmarks),
            Setting::Graces => on(config.show_graces),
            Setting::Beacons => on(config.show_beacons),
            Setting::Coop => on(config.coop_players),
            Setting::HideInBossFights => on(config.hide_in_boss_fights),
            Setting::HideInCaves => on(config.hide_in_caves),
            Setting::Reset | Setting::Close => None,
        }
    }

    fn toggle(self, values: &mut Values) -> Option<()> {
        let c = &mut *values.config;
        let flag = match self {
            Setting::Visible => &mut *values.visible,
            Setting::Rotate => &mut c.rotate,
            Setting::Compass => &mut c.compass,
            Setting::FullMap => &mut c.full_map,
            Setting::Trail => &mut c.trail,
            Setting::Items => &mut c.show_items,
            Setting::Bosses => &mut c.show_bosses,
            Setting::Npcs => &mut c.show_npcs,
            Setting::Landmarks => &mut c.show_landmarks,
            Setting::Graces => &mut c.show_graces,
            Setting::Beacons => &mut c.show_beacons,
            Setting::Coop => &mut c.coop_players,
            Setting::HideInBossFights => &mut c.hide_in_boss_fights,
            Setting::HideInCaves => &mut c.hide_in_caves,
            _ => return None,
        };
        *flag = !*flag;
        Some(())
    }

    /// Esquerda (-1) / direita (+1). Ligar/desligar não repete ao segurar.
    pub fn adjust(self, values: &mut Values, direction: f32, repeat: bool) {
        let c = &mut *values.config;
        let step = |value: &mut f32, by: f32, min: f32, max: f32| {
            *value = ((*value + by * direction) / by).round() * by;
            *value = value.clamp(min, max);
        };
        match self {
            Setting::Zoom => step(&mut c.zoom, 10.0, ZOOM_MIN, ZOOM_MAX),
            Setting::Size => step(&mut c.size, 0.1, 0.5, 2.5),
            Setting::Opacity => step(&mut c.opacity, 0.05, 0.2, 1.0),
            Setting::Margin => step(&mut c.margin, 4.0, 0.0, 400.0),
            // Zoom do radar em proporção: de 200 m a 8 km em poucos toques.
            Setting::BigZoom => {
                c.big_map_zoom =
                    (c.big_map_zoom * 1.25f32.powf(direction)).clamp(BIG_ZOOM_MIN, BIG_ZOOM_MAX);
            }
            Setting::BigSize => step(&mut c.big_map_size, 0.05, 0.4, 0.95),
            Setting::BigOpacity => step(&mut c.big_map_opacity, 0.05, 0.2, 1.0),
            Setting::Corner => {
                if !repeat {
                    let i = Corner::ALL.iter().position(|&k| k == c.corner).unwrap_or(0) as i32;
                    let n = Corner::ALL.len() as i32;
                    c.corner = Corner::ALL[(i + direction as i32).rem_euclid(n) as usize];
                }
            }
            Setting::Reset | Setting::Close => {}
            _ => {
                if !repeat {
                    self.toggle(values);
                }
            }
        }
    }

    /// A / Enter / clique no nome: alterna, avança, ou executa a ação.
    pub fn activate(self, values: &mut Values) -> Outcome {
        match self {
            Setting::Close => Outcome::Close,
            Setting::Reset => {
                *values.config = Config::default();
                Outcome::None
            }
            Setting::Corner => {
                self.adjust(values, 1.0, false);
                Outcome::None
            }
            _ => {
                self.toggle(values);
                Outcome::None
            }
        }
    }

    /// Opções numéricas (ou de lista) mostram as setas `<  >` quando selecionadas.
    pub fn has_arrows(self) -> bool {
        matches!(
            self,
            Setting::Zoom
                | Setting::Size
                | Setting::Opacity
                | Setting::Corner
                | Setting::Margin
                | Setting::BigZoom
                | Setting::BigSize
                | Setting::BigOpacity
        )
    }
}

pub enum Outcome {
    None,
    Close,
}

fn distance(meters: f32) -> String {
    if meters >= 1000.0 {
        format!("{:.1} km", meters / 1000.0)
    } else {
        format!("{:.0} m", meters)
    }
}

// ---------------------------------------------------------------------------------------
// Navegação pelo controle
// ---------------------------------------------------------------------------------------

const PAD_UP: u16 = 0x0001;
const PAD_DOWN: u16 = 0x0002;
const PAD_LEFT: u16 = 0x0004;
const PAD_RIGHT: u16 = 0x0008;
const PAD_A: u16 = 0x1000;
const PAD_B: u16 = 0x2000;
/// Segurando esquerda/direita (ou cima/baixo): começa a repetir depois disso, e então a cada
/// `REPEAT`.
const REPEAT_DELAY: f32 = 0.4;
const REPEAT: f32 = 0.1;

pub enum NavEvent {
    Adjust(Setting, f32, bool),
    Activate(Setting),
    Back,
}

#[derive(Default)]
pub struct Nav {
    /// Índice em `entries` (sempre um `Item`).
    pub selected: usize,
    horizontal: f32,
    vertical: f32,
}

impl Nav {
    pub fn setting(&self, entries: &[Entry]) -> Option<Setting> {
        match entries.get(self.selected) {
            Some(Item(setting)) => Some(*setting),
            _ => None,
        }
    }

    /// Garante que a seleção aponta para uma opção (pula títulos).
    pub fn fix(&mut self, entries: &[Entry]) {
        if self.setting(entries).is_none() {
            self.selected = entries.iter().position(|e| matches!(e, Item(_))).unwrap_or(0);
        }
    }

    pub fn move_by(&mut self, entries: &[Entry], delta: i32) {
        self.fix(entries);
        let n = entries.len() as i32;
        let mut i = self.selected as i32;
        for _ in 0..n {
            i = (i + delta).rem_euclid(n);
            if matches!(entries[i as usize], Item(_)) {
                self.selected = i as usize;
                return;
            }
        }
    }

    /// Um frame de controle: devolve o que fazer (a seleção já é movida aqui).
    pub fn step(
        &mut self,
        entries: &[Entry],
        buttons: u16,
        just_pressed: u16,
        dt: f32,
    ) -> Vec<NavEvent> {
        self.fix(entries);
        let mut events = Vec::new();

        let vertical = if buttons & PAD_UP != 0 {
            -1
        } else if buttons & PAD_DOWN != 0 {
            1
        } else {
            0
        };
        if vertical == 0 {
            self.vertical = 0.0;
        } else if just_pressed & (PAD_UP | PAD_DOWN) != 0 {
            self.move_by(entries, vertical);
            self.vertical = REPEAT_DELAY;
        } else {
            self.vertical -= dt;
            if self.vertical <= 0.0 {
                self.move_by(entries, vertical);
                self.vertical = REPEAT;
            }
        }

        let horizontal = if buttons & PAD_LEFT != 0 {
            -1.0
        } else if buttons & PAD_RIGHT != 0 {
            1.0
        } else {
            0.0
        };
        if let Some(setting) = self.setting(entries) {
            if horizontal == 0.0 {
                self.horizontal = 0.0;
            } else if just_pressed & (PAD_LEFT | PAD_RIGHT) != 0 {
                events.push(NavEvent::Adjust(setting, horizontal, false));
                self.horizontal = REPEAT_DELAY;
            } else {
                self.horizontal -= dt;
                if self.horizontal <= 0.0 {
                    events.push(NavEvent::Adjust(setting, horizontal, true));
                    self.horizontal = REPEAT;
                }
            }
            if just_pressed & PAD_A != 0 {
                events.push(NavEvent::Activate(setting));
            }
        }
        if just_pressed & PAD_B != 0 {
            events.push(NavEvent::Back);
        }
        events
    }
}

// ---------------------------------------------------------------------------------------
// Desenho
// ---------------------------------------------------------------------------------------

/// Uma linha desenhada, para o mouse: índice em `entries`, retângulo e onde fica o valor.
pub struct RowRect {
    pub index: usize,
    pub min: [f32; 2],
    pub max: [f32; 2],
    /// Meio da área do valor (clique à esquerda diminui, à direita aumenta).
    pub value_center: f32,
}

pub struct Panel<'a> {
    pub title: &'a str,
    pub entries: &'a [Entry],
    pub selected: usize,
    pub footer: &'a [String],
    /// Escala de tamanhos (1.0 em 1080p).
    pub scale: f32,
    /// Opacidade geral (fade de aparecer/sumir).
    pub alpha: f32,
}

impl Panel<'_> {
    fn color(&self, [r, g, b]: [u8; 3], opacity: f32) -> ImColor32 {
        ImColor32::from_rgba(r, g, b, ((opacity * self.alpha).clamp(0.0, 1.0) * 255.0) as u8)
    }

    fn line(&self, ui: &Ui) -> f32 {
        ui.text_line_height() * 1.45
    }

    fn rows(&self, config: &Config, visible: bool) -> Vec<(usize, &'static str, Option<String>)> {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| match entry {
                Item(setting) => Some((i, setting.label(), setting.value(config, visible))),
                Header(_) => None,
            })
            .collect()
    }

    /// Largura e altura do painel.
    pub fn measure(&self, ui: &Ui, config: &Config, visible: bool) -> [f32; 2] {
        let s = self.scale;
        let pad = 14.0 * s;
        let line = self.line(ui);
        let rows = self.rows(config, visible);
        let label_width = rows.iter().map(|(_, l, _)| ui.calc_text_size(l)[0]).fold(0.0, f32::max);
        let value_width = rows
            .iter()
            .filter_map(|(_, _, v)| v.as_ref())
            .map(|v| ui.calc_text_size(format!("<  {v}  >"))[0])
            .fold(0.0, f32::max);
        let headers = self
            .entries
            .iter()
            .filter_map(|e| match e {
                Header(h) => Some(ui.calc_text_size(h)[0]),
                Item(_) => None,
            })
            .fold(0.0, f32::max);
        let footer_width = self.footer.iter().map(|f| ui.calc_text_size(f)[0]).fold(0.0, f32::max);
        let title_width = ui.calc_text_size(self.title)[0];
        let width = (label_width + value_width + 28.0 * s)
            .max(footer_width)
            .max(headers)
            .max(title_width)
            + pad * 2.0;

        let header_count = self.entries.iter().filter(|e| matches!(e, Header(_))).count();
        let height = pad * 2.0
            + line * 1.2 // título
            + line * rows.len() as f32
            + line * 1.1 * header_count as f32
            + if self.footer.is_empty() { 0.0 } else { 8.0 * s + line * 0.85 * self.footer.len() as f32 };
        [width, height]
    }

    /// Desenha com o canto superior esquerdo em `at`; devolve os retângulos das linhas.
    pub fn draw(
        &self,
        ui: &Ui,
        draw_list: &DrawListMut,
        at: [f32; 2],
        config: &Config,
        visible: bool,
    ) -> Vec<RowRect> {
        let s = self.scale;
        let pad = 14.0 * s;
        let line = self.line(ui);
        let [width, height] = self.measure(ui, config, visible);
        let [x, y] = at;

        draw_list
            .add_rect([x, y], [x + width, y + height], self.color(BACKGROUND, 0.86))
            .filled(true)
            .rounding(8.0 * s)
            .build();
        draw_list
            .add_rect([x, y], [x + width, y + height], self.color(PALE_GOLD, 0.7))
            .rounding(8.0 * s)
            .thickness(1.5 * s)
            .build();

        let text = |at: [f32; 2], color: ImColor32, value: &str| {
            draw_list.add_text([at[0] + 1.0, at[1] + 1.0], self.color(BLACK, 0.8), value);
            draw_list.add_text(at, color, value);
        };

        let mut row_y = y + pad;
        text([x + pad, row_y], self.color(BRIGHT_GOLD, 1.0), self.title);
        row_y += line * 1.2;

        let mut rects = Vec::new();
        for (i, entry) in self.entries.iter().enumerate() {
            match entry {
                Header(title) => {
                    row_y += line * 0.25;
                    if !title.is_empty() {
                        text([x + pad, row_y], self.color(PALE_GOLD, 0.55), title);
                        let [tw, th] = ui.calc_text_size(title);
                        let line_y = row_y + th * 0.55;
                        draw_list
                            .add_line(
                                [x + pad + tw + 8.0 * s, line_y],
                                [x + width - pad, line_y],
                                self.color(PALE_GOLD, 0.25),
                            )
                            .thickness(1.0 * s)
                            .build();
                    }
                    row_y += line * 0.85;
                }
                Item(setting) => {
                    let selected = i == self.selected;
                    let min = [x + 4.0 * s, row_y - line * 0.15];
                    let max = [x + width - 4.0 * s, row_y + line * 0.85];
                    if selected {
                        draw_list
                            .add_rect(min, max, self.color(PALE_GOLD, 0.22))
                            .filled(true)
                            .rounding(4.0 * s)
                            .build();
                    }
                    let color = if selected {
                        self.color(BRIGHT_GOLD, 1.0)
                    } else {
                        self.color(PALE_GOLD, 0.9)
                    };
                    let mut value_center = max[0] - pad;
                    match setting.value(config, visible) {
                        Some(value) => {
                            text([x + pad, row_y], color, setting.label());
                            let shown = if selected && setting.has_arrows() {
                                format!("<  {value}  >")
                            } else {
                                value
                            };
                            let value_width = ui.calc_text_size(&shown)[0];
                            let value_x = x + width - pad - value_width;
                            value_center = value_x + value_width / 2.0;
                            text([value_x, row_y], color, &shown);
                        }
                        None => {
                            // Ações ficam centralizadas.
                            let label = setting.label();
                            let label_width = ui.calc_text_size(label)[0];
                            text([x + (width - label_width) / 2.0, row_y], color, label);
                        }
                    }
                    rects.push(RowRect { index: i, min, max, value_center });
                    row_y += line;
                }
            }
        }

        if !self.footer.is_empty() {
            row_y += 8.0 * s;
            for hint in self.footer {
                text([x + pad, row_y], self.color(PALE_GOLD, 0.6), hint);
                row_y += line * 0.85;
            }
        }
        rects
    }
}
