//! Idrox Client : HUD personnalisable, hitbox et fullbright pour Cinnabar. Touche L = menu.

use mod_api::bindings::{
    Guest,
    cinnabar::{
        extension::{camera, clock, environment, gameplay, hud, input, panel, player_state, render, settings},
        world_draw::drawing::{
            self, Anchor, Blend, Cap, Depth, GeometrySpec, Handle, Instance, Join, Polyline,
            Transform, Vertex, WidthMode, WorldAnchor,
        },
    },
};
use mod_api::bindings::cinnabar::extension::{gameplay::Vector3, render::{Line, LinePattern, Rgba}};
use std::cell::RefCell;
use std::collections::VecDeque;

const COUNT: usize = 17;
const NAMES: [&str; COUNT] = ["CPS", "FPS", "Ping", "Coords", "Touches", "Heure", "Hitbox", "Fullbright", "Beau", "Zoom C", "Sprint", "Viseur", "Armure", "Hotbar", "Halo", "Chapeau", "Trainee"];
const CPS: usize = 0;
const FPS: usize = 1;
const PING: usize = 2;
const COORDS: usize = 3;
const KEYS: usize = 4;
const HITBOX: usize = 6;
const FULLBRIGHT: usize = 7;
const BEAU: usize = 8;
const ZOOM: usize = 9;
const SPRINT: usize = 10;
const VISEUR: usize = 11;
const ARMURE: usize = 12;
const HOTBAR: usize = 13;
const HALO: usize = 14;
const CROWN: usize = 15;
const TRAIL: usize = 16;
const CATEGORIES: [(&str, &[usize]); 5] = [
    ("Tout", &[1, 0, 2, 3, 4, 12, 5, 11, 6, 7, 8, 9, 10, 14, 15, 16]),
    ("Ecran", &[1, 0, 2, 3, 4, 12, 5, 11]),
    ("Jeu", &[6, 7, 8, 9, 10]),
    ("Cosmetiques", &[14, 15, 16]),
    ("Viseur", &[11]),
];
const ICONS: [&str; COUNT] = [
    "iron_sword", "clock", "ender_pearl", "compass", "lever", "clock", "armor_stand", "torch",
    "painting", "spyglass", "feather", "arrow", "diamond_chestplate", "chest", "glowstone_dust",
    "golden_helmet", "blaze_powder",
];
thread_local!(static PATH: RefCell<VecDeque<(f32, f32, f32)>> = RefCell::new(VecDeque::new()));
/// Thème : nom, fond, cartes, accent, éteint, texte.
struct Theme {
    name: &'static str,
    bg: &'static str,
    card: &'static str,
    accent: &'static str,
    off: &'static str,
    text: &'static str,
}
const fn theme(name: &'static str, bg: &'static str, card: &'static str, accent: &'static str, off: &'static str, text: &'static str) -> Theme {
    Theme { name, bg, card, accent, off, text }
}
const THEMES: [Theme; 6] = [
    theme("Violet", "[0.08,0.05,0.14]", "[0.6,0.45,1]", "[0.55,0.3,0.95]", "[0.3,0.27,0.38]", "[1,1,1]"),
    theme("Rose", "[0.24,0.05,0.14]", "[1,0.5,0.75]", "[0.93,0.28,0.6]", "[0.42,0.2,0.3]", "[1,1,1]"),
    theme("Fleurs", "[0.05,0.17,0.1]", "[0.7,0.95,0.6]", "[0.85,0.35,0.55]", "[0.22,0.34,0.25]", "[1,1,1]"),
    theme("Galaxie", "[0.02,0.02,0.09]", "[0.35,0.5,1]", "[0.3,0.25,0.8]", "[0.16,0.17,0.3]", "[1,1,1]"),
    theme("Dessin", "[0.98,0.97,0.92]", "[0.45,0.3,0.75]", "[0.76,0.68,0.98]", "[0.82,0.8,0.76]", "[0.12,0.08,0.2]"),
    theme("Bleu", "[0.03,0.08,0.22]", "[0.35,0.65,1]", "[0.15,0.45,0.95]", "[0.2,0.28,0.45]", "[1,1,1]"),
];
thread_local!(static THEME: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Couleur du menu selon le thème ; le HUD (hors menu) garde ses couleurs.
fn tint(color: &str) -> &str {
    let index = THEME.get();
    if index == 0 || index >= THEMES.len() {
        return color;
    }
    let t = &THEMES[index];
    match color {
        "[0.08,0.05,0.14]" => t.bg,
        "[0.6,0.45,1]" => t.card,
        "[0.55,0.3,0.95]" | "[0.6,0.35,1.0]" => t.accent,
        "[0.3,0.27,0.38]" => t.off,
        "[1,1,1]" if t.name == "Dessin" => "[0.35,0.2,0.65]",
        other => other,
    }
}

fn ink() -> &'static str {
    THEMES.get(THEME.get()).map_or("[1,1,1]", |t| t.text)
}

/// Petits dessins du thème, derrière les cartes.
fn decorate(page: &mut Page) {
    // Peu d'éléments : le budget de calcul d'un mod est limité.
    match THEMES[THEME.get() % THEMES.len()].name {
        "Fleurs" => {
            page.rect(50, 150, 5, 15, "[1,0.6,0.8]", 1.0, 2);
            page.rect(45, 155, 15, 5, "[1,0.6,0.8]", 1.0, 2);
        }
        "Galaxie" => {
            page.rect(30, 150, 2, 2, "[1,0.95,1]", 1.0, 2);
            page.rect(72, 168, 2, 2, "[1,0.95,1]", 1.0, 2);
        }
        "Dessin" => {
            page.rect(3, 2, 450, 2, "[0.35,0.2,0.65]", 0.8, 2);
            page.rect(6, 217, 449, 2, "[0.35,0.2,0.65]", 0.8, 2);
        }
        _ => {}
    }
}
thread_local!(static DIRTY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
const HATS: [&str; 5] = ["Couronne", "Haut-de-forme", "Sorcier", "Noel", "Paille"];
const TRAILS: [&str; 5] = ["Ruban", "Arc-en-ciel", "Helice", "Etoiles", "Flammes"];
const SIGHTS: [&str; 11] = [
    "Croix", "Point", "Croix + point", "Carre", "Losange", "En T",
    "Cercle + croix", "Lunette", "Cercle + point", "Cible", "Cercle",
];
const GRANTS: &str = r#"{"hud":true,"controls":true,"player_state":true,"players":true,"entities":true,"world_draw":true,"fullbright":true,"clock":true,"settings":true,"render":true,"environment":true,"camera":true,"movement":true}"#;
#[used]
#[unsafe(link_section = "cinnabar:grants")]
static DECLARED: [u8; GRANTS.len()] = {
    let mut out = [0; GRANTS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = GRANTS.as_bytes()[i];
        i += 1;
    }
    out
};
/// Image claire et nette, sans flou ni halo : ombres relevées, couleurs vives.
/// param(0u) règle l'intensité.
const BEAU_SHADER: &str = "fn effect(uv: vec2<f32>) -> vec3<f32> {
    let k = param(0u);
    let t = fwidth(uv);
    let c = scene(uv);
    let n = scene(uv + vec2<f32>(t.x, 0.0)) + scene(uv - vec2<f32>(t.x, 0.0))
        + scene(uv + vec2<f32>(0.0, t.y)) + scene(uv - vec2<f32>(0.0, t.y));
    var col = max(c + (c * 4.0 - n) * 0.14 * k, vec3<f32>(0.0));
    col = col + col * (vec3<f32>(1.0) - min(col, vec3<f32>(1.0))) * 0.35 * k;
    let grey = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    return max(mix(vec3<f32>(grey), col, 1.0 + 0.22 * k), vec3<f32>(0.0));
}";
/// Les modules avant cet indice sont du HUD, les suivants sont visuels.
const FIRST_VISUAL: usize = HITBOX;
const TABS: [&str; 4] = ["Tous", "HUD", "Visuel", "Config"];
const PALETTE: [(&str, [f32; 3]); 9] = [
    ("Blanc", [1.0, 1.0, 1.0]),
    ("Rouge", [1.0, 0.25, 0.25]),
    ("Orange", [1.0, 0.6, 0.1]),
    ("Jaune", [1.0, 0.95, 0.2]),
    ("Vert", [0.3, 0.95, 0.35]),
    ("Cyan", [0.2, 0.9, 1.0]),
    ("Bleu", [0.35, 0.55, 1.0]),
    ("Violet", [0.75, 0.4, 1.0]),
    ("Rose", [1.0, 0.35, 0.9]),
];
/// Touches de zoom au choix ; l'indice est rangé dans le champ couleur.
const ZOOM_KEYS: [(&str, &str); 8] = [
    ("KeyC", "C"), ("KeyV", "V"), ("KeyB", "B"), ("KeyX", "X"),
    ("KeyG", "G"), ("KeyH", "H"), ("KeyR", "R"), ("KeyF", "F"),
];
const MAX_HITBOXES: usize = 12;

#[derive(Clone, Copy, PartialEq)]
enum View {
    Menu,
    Settings(usize),
    Editor,
}

/// Réglages d'un module. Pour la hitbox, `size` est l'épaisseur du trait.
#[derive(Clone, Copy)]
struct Style {
    x: f32,
    y: f32,
    color: usize,
    size: f32,
    back: bool,
}

fn default_style(i: usize) -> Style {
    Style { x: 4.0, y: 4.0 + i.min(5) as f32 * 18.0, color: 0, size: 1.0, back: true }
}

struct State {
    on: [bool; COUNT],
    style: [Style; COUNT],
    view: View,
    tab: usize,
    /// Module en cours de déplacement et écart entre la souris et son coin.
    drag: Option<(usize, f32, f32)>,
    keys: String,
    coords: Option<(f32, f32, f32)>,
    time: f32,
    left: VecDeque<f32>,
    right: VecDeque<f32>,
    frames: u32,
    frame_time: f32,
    fps: u32,
    hud_timer: f32,
    hud: String,
    cube: Option<Handle>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        on: [true, true, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false],
        style: std::array::from_fn(default_style),
        view: View::Menu,
        tab: 0,
        drag: None,
        keys: String::new(),
        coords: None,
        time: 0.0,
        left: VecDeque::new(),
        right: VecDeque::new(),
        frames: 0,
        frame_time: 0.0,
        fps: 0,
        hud_timer: 1.0,
        hud: String::new(),
        cube: None,
    });
}

/// Un rectangle de couleur placé depuis le coin haut gauche de son parent.
fn rect(name: &str, x: i32, y: i32, w: i32, h: i32, color: &str, alpha: f32, layer: i32) -> String {
    let color = tint(color);
    format!(
        r#"{{"{name}":{{"type":"image","texture":"textures/ui/White","color":{color},"alpha":{alpha},"size":[{w},{h}],"offset":[{x},{y}],"anchor_from":"top_left","anchor_to":"top_left","layer":{layer}}}}}"#
    )
}

fn label(name: &str, x: i32, y: i32, text: &str) -> String {
    format!(
        r#"{{"{name}":{{"type":"label","text":"{text}","color":{},"offset":[{x},{y}],"anchor_from":"top_left","anchor_to":"top_left","layer":5}}}}"#,
        ink()
    )
}

/// Texte centré horizontalement dans sa carte.
fn centered(name: &str, y: i32, text: &str) -> String {
    format!(
        r#"{{"{name}":{{"type":"label","text":"{text}","color":{},"offset":[0,{y}],"anchor_from":"top_middle","anchor_to":"top_middle","layer":5}}}}"#,
        ink()
    )
}

fn button(name: &str, x: i32, y: i32, w: i32, h: i32, action: &str, children: &[String]) -> String {
    format!(
        r#"{{"{name}":{{"type":"button","size":[{w},{h}],"offset":[{x},{y}],"anchor_from":"top_left","anchor_to":"top_left","layer":3,"button_mappings":[{{"from_button_id":"button.menu_select","to_button_id":"{action}","mapping_type":"pressed"}}],"controls":[{}]}}}}"#,
        children.join(",")
    )
}

fn rgb(color: usize) -> String {
    let [r, g, b] = PALETTE[color].1;
    format!("[{r},{g},{b}]")
}

/// Construit une page : les éléments JSON-UI et les boutons qu'ils déclenchent.
#[derive(Default)]
struct Page {
    items: Vec<String>,
    controls: Vec<String>,
}

impl Page {
    #[allow(clippy::too_many_arguments)]
    fn click(&mut self, id: &str, x: i32, y: i32, w: i32, h: i32, children: &[String]) {
        let index = self.controls.len();
        self.controls.push(format!(r#"{{"kind":"button","id":"{id}","label":"{id}"}}"#));
        self.items.push(button(&format!("b{index}"), x, y, w, h, &format!("mod.control:{index}"), children));
    }

    /// Bouton simple : un fond et un texte.
    fn text_button(&mut self, id: &str, x: i32, y: i32, w: i32, text: &str, alpha: f32) {
        self.click(id, x, y, w, 20, &[rect("bg", 0, 0, w, 20, "[1,1,1]", alpha, 3), centered("t", 6, text)]);
    }

    fn label(&mut self, x: i32, y: i32, text: &str) {
        let name = format!("l{}", self.items.len());
        self.items.push(label(&name, x, y, text));
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: &str, alpha: f32, layer: i32) {
        let name = format!("r{}", self.items.len());
        self.items.push(rect(&name, x, y, w, h, color, alpha, layer));
    }

    /// `frame` : taille de la fenêtre du menu, ou rien pour l'éditeur plein écran.
    fn publish(&self, frame: Option<(i32, i32)>) {
        self.publish_with(frame, &[]);
    }

    fn publish_with(&self, frame: Option<(i32, i32)>, bindings: &[String]) {
        let (size, options) = match frame {
            Some((w, h)) => (
                format!("[{w},{h}]"),
                format!(r#""show_gameplay_hud":true,"reference_size":[{},{}],"#, w + 20, h + 20),
            ),
            None => (r#"["100%","100%"]"#.into(), String::new()),
        };
        let document = format!(
            r#"{{"namespace":"idrox","root":{{"type":"panel","size":{size},"controls":[{}]}}}}"#,
            self.items.join(",")
        );
        let json = format!(
            r#"{{{options}"controls":[{}],"surface":{{"screen":"idrox.root","document":"{}","bindings":{{{}}}}}}}"#,
            self.controls.join(","),
            escape(&document),
            bindings.join(",")
        );
        if let Err(error) = panel::set_content(&json) {
            let _ = hud::set_label(&format!("Idrox: menu refusé ({})", short(&error)));
        }
    }
}

/// Le document JSON-UI est transmis sous forme de chaîne JSON.
/// Une seule passe avec la place réservée d'avance : le budget par image est limité.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    let mut start = 0;
    for (i, byte) in text.bytes().enumerate() {
        if byte == b'"' || byte == b'\\' {
            out.push_str(&text[start..i]);
            out.push('\\');
            start = i;
        }
    }
    out.push_str(&text[start..]);
    out
}

/// Cadre commun : fond, titre, bouton de fermeture.
fn window(title: &str) -> Page {
    let mut page = Page::default();
    page.rect(0, 0, 460, 220, "[0.08,0.05,0.14]", 0.92, 1);
    if title == "IDROX CLIENT" {
        page.rect(106, 36, 1, 178, "[0.6,0.45,1]", 0.6, 2);
    }
    page.rect(0, 30, 460, 1, "[1,1,1]", 0.6, 2);
    page.rect(10, 9, 4, 14, "[0.6,0.35,1.0]", 1.0, 4);
    page.label(20, 12, title);
    let index = page.controls.len();
    page.controls.push(format!(r#"{{"kind":"button","id":"c{index}","label":"X"}}"#));
    page.items.push(button("close", 434, 6, 20, 18, "mod.close", &[
        rect("bg", 0, 0, 20, 18, "[1,1,1]", 0.14, 3),
        label("x", 7, 5, "X"),
    ]));
    page
}

/// Catégorie Viseur : modèles, épaisseur, taille et couleur.
fn sight_page(page: &mut Page, s: &State) {
    let style = s.style[VISEUR];
    let kind = style.x as usize % SIGHTS.len();
    // Peu de boutons : le budget de calcul d'un mod est limité.
    let count = SIGHTS.len();
    page.text_button(&format!("sight-{}", (kind + count - 1) % count), 112, 62, 30, "<", 0.3);
    page.label(160, 68, &format!("Modele {}/{count} : {}", kind + 1, SIGHTS[kind]));
    page.text_button(&format!("sight-{}", (kind + 1) % count), 413, 62, 30, ">", 0.3);
    page.label(112, 100, &format!("Epaisseur : {}", style.y as usize % 4 + 1));
    page.text_button("thick-0", 240, 94, 30, "-", 0.2);
    page.text_button("thick-1", 276, 94, 30, "+", 0.2);
    page.label(112, 128, &format!("Taille : {:.0}%", style.size * 100.0));
    page.text_button("vsize-0", 240, 122, 30, "-", 0.2);
    page.text_button("vsize-1", 276, 122, 30, "+", 0.2);
    page.label(112, 156, &format!("Couleur : {}", PALETTE[style.color].0));
    page.text_button(&format!("vcol-{}", (style.color + 1) % PALETTE.len()), 240, 150, 100, "Changer", 0.2);
    let text = if s.on[VISEUR] { "Viseur : Active" } else { "Viseur : Desactive" };
    let color = if s.on[VISEUR] { "[0.55,0.3,0.95]" } else { "[0.3,0.27,0.38]" };
    page.click("on-11", 112, 189, 331, 20, &[
        rect("bg", 0, 0, 331, 20, color, 1.0, 3),
        centered("t", 6, text),
    ]);
}

/// Anneau centré en peu de barres (budget de calcul limité) : 4 côtés et 2 carrés par coin.
fn ring_bars(bars: &mut Vec<(i32, i32, i32, i32)>, radius: i32, thick: i32) {
    let flat = (radius * 2 / 5).max(1);
    let (side, far) = (flat * 2 + 1, radius - thick + 1);
    bars.extend([(-flat, -radius, side, thick), (-flat, far, side, thick), (-radius, -flat, thick, side), (far, -flat, thick, side)]);
    let size = thick.max((radius - flat) / 3 + 1);
    for k in 1..3 {
        let x = flat + (radius - size + 1 - flat) * k / 3;
        let y = radius - size + 1 - (radius - flat) * (k - 1) / 3 - (radius - flat) / 3 + (size - 1) / 2;
        let y = y.min(radius - size + 1);
        for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let left = if sx > 0 { x } else { -x - size + 1 };
            let top = if sy > 0 { y } else { -y - size + 1 };
            bars.push((left, top, size, size));
        }
    }
}

/// Menu à cartes : catégories en haut, pages de six, actions à gauche.
fn menu_page(s: &State) {
    let mut page = window("IDROX CLIENT");
    decorate(&mut page);
    let (category, number) = ((s.tab / 10) % CATEGORIES.len(), s.tab % 10);
    for (c, (name, _)) in CATEGORIES.iter().enumerate() {
        let alpha = if c == category { 0.45 } else { 0.14 };
        page.text_button(&format!("cat-{c}"), 110 + c as i32 * 69, 36, 66, name, alpha);
    }
    if category == 4 {
        sight_page(&mut page, s);
    }
    let list: &[usize] = if category == 4 { &[] } else { CATEGORIES[category].1 };
    let pages = list.len().div_ceil(6).max(1);
    let number = number.min(pages - 1);
    let mut bindings = Vec::new();
    for (slot, &i) in list.iter().skip(number * 6).take(6).enumerate() {
        let x = 110 + (slot as i32 % 3) * 116;
        let y = 60 + (slot as i32 / 3) * 79;
        let on = s.on[i];
        page.rect(x, y, 111, 75, "[0.6,0.45,1]", 0.14, 2);
        page.items.push(format!(
            r##"{{"ic{i}":{{"type":"custom","renderer":"inventory_item_renderer","size":[18,18],"offset":[{},{}],"anchor_from":"top_left","anchor_to":"top_left","layer":5,"bindings":[{{"binding_name":"#i{i}","binding_name_override":"#item_renderer_data"}}]}}}}"##,
            x + 46,
            y + 3
        ));
        bindings.push(format!(r##""#i{i}":{{"item":{{"identifier":"minecraft:{}","metadata":0}}}}"##, ICONS[i]));
        page.label(x + 6, y + 24, NAMES[i]);
        page.click(&format!("set-{i}"), x + 5, y + 36, 101, 17, &[
            rect("bg", 0, 0, 101, 17, "[1,1,1]", 0.14, 3),
            centered("t", 4, "Options"),
        ]);
        let (text, color) = if on { ("Active", "[0.55,0.3,0.95]") } else { ("Desactive", "[0.3,0.27,0.38]") };
        page.click(&format!("on-{i}"), x + 5, y + 55, 101, 17, &[
            rect("bg", 0, 0, 101, 17, color, 1.0, 3),
            centered("t", 4, text),
        ]);
    }
    page.text_button("editor", 8, 36, 94, "Placer le HUD", 0.3);
    page.text_button("reset-all", 8, 59, 94, "Reinitialiser", 0.14);
    let current = s.style[HOTBAR].color % THEMES.len();
    let next = (current + 1) % THEMES.len();
    page.label(12, 88, "Theme (clic)");
    page.text_button(&format!("theme-{next}"), 8, 102, 94, THEMES[current].name, 0.3);
    if number > 0 {
        page.text_button("pg-0", 8, 188, 30, "<", 0.2);
    }
    if number + 1 < pages {
        page.text_button("pg-1", 72, 188, 30, ">", 0.2);
    }
    page.label(45, 194, &format!("{}/{pages}", number + 1));
    page.publish_with(Some((460, 220)), &bindings);
}

/// Page de réglages d'un module.
fn settings_page(s: &State, i: usize) {
    let style = s.style[i];
    let mut page = window(&format!("Réglages : {}", NAMES[i]));
    if ![BEAU, ZOOM, SPRINT, FULLBRIGHT, ARMURE].contains(&i) {
        page.label(16, 44, &format!("Couleur : {}", PALETTE[style.color].0));
        for c in 0..PALETTE.len() {
            let x = 16 + c as i32 * 34;
            let mark = if c == style.color { 1.0 } else { 0.0 };
            page.rect(x - 2, 58, 30, 24, "[1,1,1]", mark, 2);
            page.click(&format!("col-{c}"), x, 60, 26, 20, &[rect("c", 0, 0, 26, 20, &rgb(c), 1.0, 4)]);
        }
    }
    if i == ZOOM {
        page.label(16, 50, &format!("Touche : {}", ZOOM_KEYS[style.color].1));
        page.text_button("key-next", 150, 44, 90, "Changer", 0.2);
    }
    if i == SPRINT {
        let text = if style.back { "Sneak bascule : non" } else { "Sneak bascule : oui" };
        page.text_button("back", 16, 60, 140, text, 0.2);
    }
    if i == FULLBRIGHT {
        page.label(16, 60, "Activer ou couper : aucun autre reglage.");
    }
    if i == CROWN || i == TRAIL || i == VISEUR {
        let list: &[&str] = match i {
            CROWN => &HATS,
            TRAIL => &TRAILS,
            _ => &SIGHTS,
        };
        page.label(16, 130, &format!("Modele : {}", list[s.style[i].x as usize % list.len()]));
        page.text_button("model", 150, 124, 90, "Suivant", 0.3);
    }
    if i == ARMURE {
        let text = if style.back { "Position : gauche" } else { "Position : droite" };
        page.text_button("back", 16, 60, 140, text, 0.2);
    }
    let what = match i {
        HITBOX => "Epaisseur",
        BEAU => "Intensite",
        ZOOM => "Force du zoom",
        _ => "Taille",
    };
    if i != SPRINT && i != FULLBRIGHT {
        page.label(16, 100, &format!("{what} : {:.0} %", style.size * 100.0));
        page.text_button("size-down", 150, 94, 30, "-", 0.2);
        page.text_button("size-up", 186, 94, 30, "+", 0.2);
    }
    if i < FIRST_VISUAL {
        let text = if style.back { "Fond : oui" } else { "Fond : non" };
        page.text_button("back", 16, 128, 100, text, 0.2);
        page.text_button("editor", 124, 128, 100, "Déplacer", 0.2);
    }
    page.text_button("reset", 16, 188, 100, "Par défaut", 0.2);
    page.text_button("menu", 324, 188, 100, "Retour", 0.3);
    page.publish(Some((460, 220)));
}

/// Texte affiché par un module du HUD.
fn module_text(s: &mut State, i: usize) -> String {
    let now = s.time;
    match i {
        CPS => format!("CPS {} | {}", cps(&mut s.left, now), cps(&mut s.right, now)),
        FPS => format!("FPS {}", s.fps),
        PING => match player_state::read_ping() {
            Ok(Some(ms)) => format!("Ping {ms} ms"),
            _ => "Ping --".into(),
        },
        COORDS => match s.coords {
            Some((x, y, z)) => format!("XYZ {x:.0} {y:.0} {z:.0}"),
            None => "XYZ --".into(),
        },
        KEYS => format!("Touches {}", s.keys),
        _ => match clock::read_local_time() {
            Ok(t) => {
                let secs = (t.unix_ms / 1000) as i64 + i64::from(t.utc_offset_seconds);
                let day = secs.rem_euclid(86_400);
                format!("{:02}:{:02}", day / 3600, day / 60 % 60)
            }
            Err(_) => "--:--".into(),
        },
    }
}

/// Boîte d'un module à l'écran : largeur et hauteur.
fn module_size(style: Style, text: &str) -> (f32, f32) {
    let width = hud::measure_text(text, hud::Font::Native).unwrap_or(text.len() as f32 * 6.0);
    ((width + 8.0) * style.size, 15.0 * style.size)
}

/// Les éléments JSON-UI d'un module, à sa position, sa taille et sa couleur.
fn module_items(s: &State, i: usize, text: &str) -> [String; 2] {
    let st = s.style[i];
    let (w, h) = module_size(st, text);
    let alpha = if st.back { 0.45 } else { 0.0 };
    [
        rect(&format!("bg{i}"), st.x as i32, st.y as i32, w as i32, h as i32, "[0,0,0]", alpha, 1),
        format!(
            r#"{{"t{i}":{{"type":"label","text":"{text}","color":{},"font_scale_factor":{},"offset":[{},{}],"anchor_from":"top_left","anchor_to":"top_left","layer":5}}}}"#,
            rgb(st.color),
            st.size,
            (st.x + 4.0 * st.size) as i32,
            (st.y + 3.0 * st.size) as i32,
        ),
    ]
}

/// Redessine le HUD seulement quand son contenu a changé.
fn draw_hud(s: &mut State) {
    let mut items = Vec::new();
    let mut bindings: Vec<String> = Vec::new();
    for i in 0..FIRST_VISUAL {
        if s.on[i] && s.view != View::Editor {
            let text = module_text(s, i);
            items.extend(module_items(s, i, &text));
        }
    }
    if s.view != View::Editor {
        let (width, height) = hud::read_viewport().map_or((480.0, 270.0), |v| (v.width, v.height));
        if s.on[VISEUR] {
            let (cx, cy) = (width as i32 / 2, height as i32 / 2);
            let style = s.style[VISEUR];
            let color = rgb(style.color);
            let len = (4.0 * style.size).round() as i32;
            let kind = style.x as usize % SIGHTS.len();
            // Barres (x, y, largeur, hauteur) autour du centre.
            let t = (style.y as usize % 4) as i32 + 1;
            let half = t / 2;
            let radius = (7.0 * style.size).round().clamp(4.0, 16.0) as i32;
            let cross = |bars: &mut Vec<(i32, i32, i32, i32)>, gap: i32, arm: i32| {
                bars.push((-gap - arm, -half, arm, t));
                bars.push((gap + 1, -half, arm, t));
                bars.push((-half, -gap - arm, t, arm));
                bars.push((-half, gap + 1, t, arm));
            };
            let mut bars: Vec<(i32, i32, i32, i32)> = Vec::new();
            match kind {
                1 => bars.push((-t, -t, t * 2 + 1, t * 2 + 1)),
                3 => {
                    let side = len * 2 + 1;
                    bars.extend([(-len, -len, side, t), (-len, len - t + 1, side, t), (-len, -len, t, side), (len - t + 1, -len, t, side)]);
                }
                4 => {
                    let step = ((len + 3) / 4).max(1);
                    let dot = t.max(step);
                    for k in (0..len).step_by(step as usize) {
                        bars.extend([(k, k - len, dot, dot), (len - k, k, dot, dot), (-k, len - k, dot, dot), (k - len, -k, dot, dot)]);
                    }
                }
                6 => {
                    ring_bars(&mut bars, radius, t);
                    bars.push((-2 - half, -half, 5 + t - 1, t));
                    bars.push((-half, -2 - half, t, 5 + t - 1));
                }
                7 => {
                    ring_bars(&mut bars, radius, t);
                    bars.extend([(-radius, 0, radius * 2 + 1, 1), (0, -radius, 1, radius * 2 + 1)]);
                    let block = radius / 2;
                    bars.extend([(-radius, -1, block, 3), (radius - block + 1, -1, block, 3), (-1, -radius, 3, block), (-1, radius - block + 1, 3, block)]);
                }
                8 => {
                    ring_bars(&mut bars, radius, t);
                    cross(&mut bars, radius / 2, radius - radius / 2);
                    bars.push((-half, -half, t, t));
                }
                9 => {
                    ring_bars(&mut bars, radius, t + 1);
                    bars.extend([(-radius - 2, -half, radius * 2 + 5, t), (-half, -radius - 2, t, radius * 2 + 5), (-2, -2, 5, 5)]);
                }
                10 => ring_bars(&mut bars, radius, t),
                _ => {
                    // 0 croix, 2 croix + point, 5 en T
                    cross(&mut bars, 2, len);
                    if kind == 5 {
                        bars.remove(2);
                    }
                    if kind == 2 {
                        bars.push((-half, -half, t, t));
                    }
                }
            }
            // Texte assemblé à la main : moins de calcul qu'un format! par barre.
            let mut number = String::new();
            let tail = ["\",\"type\":\"image\",\"texture\":\"textures/ui/White\",\"color\":", &color, ",\"alpha\":1,\"anchor_from\":\"top_left\",\"anchor_to\":\"top_left\",\"layer\":6,\"size\":["].concat();
            for (k, &(x, y, w, h)) in bars.iter().enumerate() {
                let mut item = String::with_capacity(220);
                let mut push = |item: &mut String, value: i32| {
                    number.clear();
                    let _ = std::fmt::Write::write_fmt(&mut number, format_args!("{value}"));
                    item.push_str(&number);
                };
                item.push_str("{\"ch");
                push(&mut item, k as i32);
                item.push_str("\":{\"type\":\"image");
                item.push_str(&tail[tail.find("\",\"texture").unwrap_or(0)..]);
                push(&mut item, w);
                item.push(',');
                push(&mut item, h);
                item.push_str("],\"offset\":[");
                push(&mut item, cx + x);
                item.push(',');
                push(&mut item, cy + y);
                item.push_str("]}}");
                items.push(item);
            }
        }
        if s.on[ARMURE] {
            if let Ok(Some(equipment)) = player_state::read_equipment() {
                let style = s.style[ARMURE];
                let icon = (16.0 * style.size).round() as i32;
                let x = if style.back { 4 } else { width as i32 - icon - 34 };
                for (i, slot) in equipment.armor.iter().enumerate() {
                    let Some(item) = &slot.item else { continue };
                    let Some(identifier) = &item.identifier else { continue };
                    let y = height as i32 - 12 - (4 - i as i32) * (icon + 2);
                    items.push(format!(
                        r##"{{"ic{i}":{{"type":"custom","renderer":"inventory_item_renderer","size":[{icon},{icon}],"offset":[{x},{y}],"anchor_from":"top_left","anchor_to":"top_left","layer":5,"bindings":[{{"binding_name":"#a{i}","binding_name_override":"#item_renderer_data"}}]}}}}"##
                    ));
                    bindings.push(format!(
                        r##""#a{i}":{{"item":{{"identifier":"{identifier}","metadata":0}}}}"##
                    ));
                    if let Some(max) = item.max_durability.filter(|max| *max > 0) {
                        let left = max.saturating_sub(item.damage.unwrap_or(0));
                        let percent = u64::from(left) * 100 / u64::from(max);
                        items.push(label(&format!("ar{i}"), x + icon + 4, y + icon / 2 - 4, &format!("{percent}%")));
                    }
                }
            }
        }
    }
    let json = if items.is_empty() {
        String::new()
    } else {
        let document = format!(
            r#"{{"namespace":"idroxhud","root":{{"type":"panel","size":["100%","100%"],"controls":[{}]}}}}"#,
            items.join(",")
        );
        format!(
            r#"{{"screen":"idroxhud.root","document":"{}","bindings":{{{}}}}}"#,
            escape(&document),
            bindings.join(",")
        )
    };
    if json != s.hud {
        match hud::set_surface(&json) {
            Ok(()) => s.hud = json,
            Err(error) => {
                let _ = hud::set_label(&format!("Idrox: HUD refusé ({})", short(&error)));
            }
        }
    }
}

/// Éditeur plein écran : chaque module activé se déplace à la souris.
fn editor_page(s: &mut State) {
    let mut page = Page::default();
    let (width, height) = hud::read_viewport().map_or((480.0, 270.0), |v| (v.width, v.height));
    let (cx, cy) = (width as i32 / 2, height as i32 / 2);
    page.label(cx - 90, cy - 30, "Glisse les modules avec la souris");
    page.text_button("menu", cx - 105, cy - 10, 100, "Terminer", 0.35);
    page.text_button("reset-all", cx + 5, cy - 10, 100, "Réinitialiser", 0.2);
    for i in 0..FIRST_VISUAL {
        if s.on[i] {
            let text = module_text(s, i);
            page.items.extend(module_items(s, i, &text));
        }
    }
    page.publish(None);
}

/// Mode Beau : plein jour, ciel dégagé, icônes d'effets masquées et image nette.
fn apply_look(s: &State) {
    let beau = s.on[BEAU];
    let _ = environment::set_weather_override(beau.then_some(environment::Weather::Clear));
    // 6000 = plein midi.
    let _ = environment::set_time_override(beau.then_some(6000));
    let mut hidden = Vec::new();
    if beau {
        hidden.push(hud::VanillaElement::StatusEffects);
    }
    if s.on[VISEUR] {
        hidden.push(hud::VanillaElement::Crosshair);
    }
    let _ = hud::set_hidden_elements(&hidden);
    if let Err(error) = render::update_pass("beau", beau, &[s.style[BEAU].size]) {
        let _ = hud::set_label(&format!("Idrox: filtre indisponible ({})", short(&error)));
    }
}

fn render_view(s: &mut State) {
    THEME.set(s.style[HOTBAR].color);
    match s.view {
        View::Menu => menu_page(s),
        View::Settings(i) => settings_page(s, i),
        View::Editor => editor_page(s),
    }
    THEME.set(0);
}

/// Réagit à un clic sur un bouton. Renvoie vrai si un réglage a changé.
fn click(s: &mut State, id: &str) -> bool {
    let (name, number) = match id.rsplit_once('-') {
        Some((name, n)) => (name, n.parse::<usize>().ok()),
        None => (id, None),
    };
    let current = match s.view {
        View::Settings(i) => Some(i),
        _ => None,
    };
    let mut saved = false;
    match (name, number, current) {
        ("tab", Some(3), _) => s.view = View::Editor,
        ("tab", Some(t), _) => s.tab = t,
        ("cat", Some(c), _) => s.tab = c * 10,
        ("theme", Some(t), _) if t < THEMES.len() => {
            s.style[HOTBAR].color = t;
            saved = true;
        }
        ("pg", Some(d), _) => {
            s.tab = if d == 1 { s.tab + 1 } else { s.tab.saturating_sub(1) };
        }
        ("on", Some(i), _) if i < COUNT => {
            s.on[i] = !s.on[i];
            if i == FULLBRIGHT {
                let _ = environment::set_fullbright(s.on[i]);
            }
            if i == BEAU || i == VISEUR {
                apply_look(s);
            }
            saved = true;
        }
        ("set", Some(i), _) if i < COUNT => s.view = View::Settings(i),
        ("col", Some(c), Some(i)) if c < PALETTE.len() => {
            s.style[i].color = c;
            saved = true;
        }
        ("size", _, Some(i)) => {
            let step = if id == "size-up" { 0.25 } else { -0.25 };
            s.style[i].size = (s.style[i].size + step).clamp(0.5, 3.0);
            saved = true;
        }
        ("key", _, Some(i)) => {
            s.style[i].color = (s.style[i].color + 1) % ZOOM_KEYS.len();
            saved = true;
        }
        ("sight", Some(k), _) if k < SIGHTS.len() => {
            s.style[VISEUR].x = k as f32;
            s.on[VISEUR] = true;
            apply_look(s);
            saved = true;
        }
        ("thick", Some(d), _) => {
            let now = s.style[VISEUR].y as usize % 4;
            s.style[VISEUR].y = if d == 1 { (now + 1).min(3) } else { now.saturating_sub(1) } as f32;
            saved = true;
        }
        ("vsize", Some(d), _) => {
            let step = if d == 1 { 0.25 } else { -0.25 };
            s.style[VISEUR].size = (s.style[VISEUR].size + step).clamp(0.5, 3.0);
            saved = true;
        }
        ("vcol", Some(c), _) if c < PALETTE.len() => {
            s.style[VISEUR].color = c;
            saved = true;
        }
        ("model", _, Some(i)) => {
            let count = if i == VISEUR { SIGHTS.len() } else { HATS.len() };
            s.style[i].x = ((s.style[i].x as usize + 1) % count) as f32;
            saved = true;
        }
        ("back", _, Some(i)) => {
            s.style[i].back = !s.style[i].back;
            saved = true;
        }
        ("reset", _, Some(i)) => {
            s.style[i] = default_style(i);
            saved = true;
        }
        ("editor", _, _) => s.view = View::Editor,
        ("menu", _, _) => s.view = View::Menu,
        _ => {}
    }
    if id == "reset-all" {
        for i in 0..COUNT {
            s.style[i].x = default_style(i).x;
            s.style[i].y = default_style(i).y;
        }
        saved = true;
    }
    saved
}

/// Format : une ligne par module, "activé,x,y,couleur,taille,fond".
fn save(s: &State) {
    let rows: Vec<String> = (0..COUNT)
        .map(|i| {
            let st = s.style[i];
            format!("{},{},{},{},{},{}", u8::from(s.on[i]), st.x, st.y, st.color, st.size, u8::from(st.back))
        })
        .collect();
    let _ = settings::save(&format!(r#"{{"v2":"{}"}}"#, rows.join(";")));
}

fn load(s: &mut State) {
    let Ok(saved) = settings::load() else {
        return;
    };
    if !saved.contains("\"v2\"") {
        return;
    }
    let Some(data) = saved.split('"').nth(3) else {
        return;
    };
    for (i, row) in data.split(';').take(COUNT).enumerate() {
        let v: Vec<f32> = row.split(',').filter_map(|n| n.parse().ok()).collect();
        if v.len() == 6 && v.iter().all(|n| n.is_finite()) {
            s.on[i] = v[0] != 0.0;
            s.style[i] = Style {
                x: v[1].clamp(0.0, 4000.0),
                y: v[2].clamp(0.0, 4000.0),
                color: (v[3] as usize).min(PALETTE.len() - 1),
                size: v[4].clamp(0.5, 3.0),
                back: v[5] != 0.0,
            };
        }
    }
}

/// Glisser-déposer dans l'éditeur.
fn drag(s: &mut State, pointer: Option<(f32, f32)>, pressed: bool, held: bool) {
    let Some((px, py)) = pointer else {
        return;
    };
    if pressed {
        for i in (0..FIRST_VISUAL).rev() {
            if !s.on[i] {
                continue;
            }
            let st = s.style[i];
            let text = module_text(s, i);
            let (w, h) = module_size(st, &text);
            if px >= st.x && px <= st.x + w && py >= st.y && py <= st.y + h {
                s.drag = Some((i, px - st.x, py - st.y));
                break;
            }
        }
    }
    let Some((i, dx, dy)) = s.drag else {
        return;
    };
    if held || pressed {
        let (width, height) = hud::read_viewport().map_or((4000.0, 4000.0), |v| (v.width, v.height));
        let x = (px - dx).clamp(0.0, width - 20.0).round();
        let y = (py - dy).clamp(0.0, height - 10.0).round();
        if x != s.style[i].x || y != s.style[i].y {
            s.style[i].x = x;
            s.style[i].y = y;
            editor_page(s);
        }
    } else {
        s.drag = None;
        save(s);
    }
}

fn short(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(80).collect()
}

fn cps(clicks: &mut VecDeque<f32>, now: f32) -> usize {
    while clicks.front().is_some_and(|t| now - t > 1.0) {
        clicks.pop_front();
    }
    clicks.len()
}

type Dot = (f32, f32, f32);

fn stroke(lines: &mut Vec<Line>, width: f32, c: [f32; 3], points: &[Dot]) {
    lines.push(Line {
        points: points.iter().map(|&(x, y, z)| Vector3 { x, y, z }).collect(),
        width,
        color: Rgba { r: c[0], g: c[1], b: c[2], a: 1.0 },
        pattern: LinePattern::Solid,
    });
}

fn circle(at: Dot, radius: f32, height: f32) -> [Dot; 13] {
    std::array::from_fn(|k| {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        (at.0 + radius * a.cos(), at.1 + height, at.2 + radius * a.sin())
    })
}

/// Un chapeau : des anneaux (rayon, hauteur) reliés entre eux.
fn hat(lines: &mut Vec<Line>, kind: usize, at: Dot, width: f32, c: [f32; 3]) {
    const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
    let rings: &[(f32, f32)] = match kind {
        0 => &[(0.29, 1.86), (0.29, 1.96)],
        1 => &[(0.42, 1.86), (0.25, 1.87), (0.25, 2.3)],
        2 => &[(0.45, 1.86), (0.27, 1.9), (0.14, 2.15), (0.01, 2.45)],
        3 => &[(0.3, 1.84), (0.3, 1.92), (0.18, 2.12), (0.04, 2.28)],
        _ => &[(0.55, 1.86), (0.27, 1.87), (0.22, 2.04)],
    };
    for (i, &(r, h)) in rings.iter().enumerate() {
        let trim = (kind == 3 && i < 2) || (kind == 1 && i == 1);
        stroke(lines, width, if trim { WHITE } else { c }, &circle(at, r, h));
    }
    let top = rings.len() - 1;
    let (low, high) = (circle(at, rings[if kind == 0 { 0 } else { 1.min(top) }].0, rings[if kind == 0 { 0 } else { 1.min(top) }].1), circle(at, rings[top].0, rings[top].1));
    for k in (0..12).step_by(2) {
        stroke(lines, width, c, &[low[k], high[k]]);
    }
    if kind == 0 {
        let base = circle(at, 0.29, 1.96);
        for k in (0..12).step_by(2) {
            let tip = (base[k].0, base[k].1 + 0.18, base[k].2);
            stroke(lines, width, c, &[base[(k + 11) % 12], tip, base[k + 1]]);
        }
    }
    if kind == 3 {
        stroke(lines, width * 1.5, WHITE, &circle(at, 0.07, 2.32));
    }
}

fn trail(lines: &mut Vec<Line>, kind: usize, path: &[Dot], width: f32, c: [f32; 3], time: f32) {
    let lift = |dy: f32| -> Vec<Dot> { path.iter().map(|&(x, y, z)| (x, y + dy, z)).collect() };
    match kind {
        0 => {
            stroke(lines, width * 2.0, c, &lift(0.5));
            stroke(lines, width, [1.0, 1.0, 1.0], &lift(0.6));
            stroke(lines, width * 2.0, c, &lift(0.7));
        }
        1 => {
            let colors = [[1.0, 0.15, 0.15], [1.0, 0.55, 0.0], [1.0, 0.95, 0.1], [0.2, 0.9, 0.3], [0.15, 0.6, 1.0], [0.6, 0.3, 1.0]];
            for (i, color) in colors.iter().enumerate() {
                stroke(lines, width * 2.0, *color, &lift(1.1 - i as f32 * 0.13));
            }
        }
        2 => {
            for phase in [0.0, std::f32::consts::PI] {
                let points: Vec<Dot> = path
                    .iter()
                    .enumerate()
                    .map(|(k, &(x, y, z))| {
                        let a = k as f32 * 0.8 + time * 6.0 + phase;
                        (x + 0.3 * a.cos(), y + 0.7 + 0.45 * a.sin(), z + 0.3 * a.cos())
                    })
                    .collect();
                stroke(lines, width, c, &points);
            }
        }
        3 => {
            for (k, &(x, y, z)) in path.iter().enumerate().step_by(3) {
                let y = y + 0.4 + (k % 4) as f32 * 0.25;
                let r = 0.12;
                stroke(lines, width, c, &[(x - r, y, z), (x + r, y, z)]);
                stroke(lines, width, c, &[(x, y - r, z), (x, y + r, z)]);
                stroke(lines, width, c, &[(x, y, z - r), (x, y, z + r)]);
            }
        }
        _ => {
            for (k, &(x, y, z)) in path.iter().enumerate().step_by(2) {
                let h = 0.25 + 0.2 * (time * 9.0 + k as f32).sin().abs();
                stroke(lines, width * 2.0, [1.0, 0.4, 0.0], &[(x - 0.1, y, z), (x, y + h, z), (x + 0.1, y, z)]);
                stroke(lines, width, [1.0, 0.9, 0.2], &[(x, y, z - 0.07), (x, y + h * 0.6, z), (x, y, z + 0.07)]);
            }
        }
    }
}

/// Cosmétiques dessinés autour de soi : visibles seulement par toi, en vue à la 3e personne.
fn draw_cosmetics(s: &State) {
    if !(s.on[HALO] || s.on[CROWN] || s.on[TRAIL]) {
        return;
    }
    let Ok(Some(world)) = player_state::read_world() else { return };
    let at = world.position;
    let look = |i: usize| (2.5 * s.style[i].size, PALETTE[s.style[i].color].1);
    let mut lines = Vec::new();
    if s.on[HALO] {
        let (width, c) = look(HALO);
        let height = 2.35 + 0.04 * (s.time * 3.0).sin();
        stroke(&mut lines, width * 2.0, c, &circle(at, 0.34, height));
        stroke(&mut lines, width, [1.0, 1.0, 1.0], &circle(at, 0.27, height));
    }
    if s.on[CROWN] {
        let (width, c) = look(CROWN);
        hat(&mut lines, s.style[CROWN].x as usize % HATS.len(), at, width, c);
    }
    if s.on[TRAIL] {
        let (width, c) = look(TRAIL);
        PATH.with(|path| {
            let mut path = path.borrow_mut();
            if path.back().is_none_or(|&(a, b, c)| (a - at.0).abs() + (b - at.1).abs() + (c - at.2).abs() > 0.25) {
                path.push_back(at);
            }
            while path.len() > 18 {
                path.pop_front();
            }
            // Le dernier point est celui des pieds : on s'arrête avant pour ne pas masquer le joueur.
            let points: Vec<Dot> = path.iter().take(path.len().saturating_sub(2)).copied().collect();
            if points.len() > 1 {
                trail(&mut lines, s.style[TRAIL].x as usize % TRAILS.len(), &points, width, c, s.time);
            }
        });
    }
    if let Err(error) = render::draw_lines(&lines) {
        let _ = hud::set_label(&format!("Idrox: cosmetiques ({})", short(&error)));
    }
}

/// Contours des autres joueurs ; boîte standard si le jeu n'en donne aucune.
fn draw_hitboxes(style: Style) {
    let me = match player_state::read_world() {
        Ok(Some(world)) => Some(world.runtime_id),
        _ => None,
    };
    let Ok(actors) = player_state::read_actors_limited(MAX_HITBOXES as u32) else {
        return;
    };
    let c = PALETTE[style.color].1;
    let mut lines = Vec::new();
    for actor in actors.iter().map(|observed| &observed.actor) {
        if Some(actor.runtime_id) == me {
            continue;
        }
        let (min, max) = match actor.boxes.first() {
            Some(b) => (b.min, b.max),
            None if actor.player => {
                let (x, y, z) = actor.position;
                ((x - 0.3, y, z - 0.3), (x + 0.3, y + 1.8, z + 0.3))
            }
            None => continue,
        };
        let p = |x: f32, y: f32, z: f32| Vector3 { x, y, z };
        let mut add = |points: Vec<Vector3>| {
            lines.push(Line {
                points,
                width: 2.0 * style.size,
                color: Rgba { r: c[0], g: c[1], b: c[2], a: 1.0 },
                pattern: LinePattern::Solid,
            });
        };
        for y in [min.1, max.1] {
            add(vec![p(min.0, y, min.2), p(max.0, y, min.2), p(max.0, y, max.2), p(min.0, y, max.2), p(min.0, y, min.2)]);
        }
        for (x, z) in [(min.0, min.2), (max.0, min.2), (max.0, max.2), (min.0, max.2)] {
            add(vec![p(x, min.1, z), p(x, max.1, z)]);
        }
    }
    let _ = render::draw_lines(&lines);
}

struct Idrox;

impl Guest for Idrox {
    fn init() {
        STATE.with_borrow_mut(|s| {
            load(s);
            let spec = render::PassSpec {
                name: "beau".into(),
                order: 0,
                source: BEAU_SHADER.into(),
                depth: false,
            };
            if let Err(error) = render::register_pass(&spec) {
                let _ = hud::set_label(&format!("Idrox: filtre refusé ({})", short(&error)));
            }
            apply_look(s);
            if s.on[FULLBRIGHT] {
                let _ = environment::set_fullbright(true);
            }
            render_view(s);
        });
    }

    fn frame() {
        let Ok(controls) = input::read_controls() else {
            let _ = hud::set_label("Idrox: autorise la permission Controls");
            return;
        };
        let _ = input::reserve_keys(&["KeyL".into()]);
        STATE.with_borrow_mut(|s| {
            s.time += controls.seconds;
            s.frames += 1;
            s.frame_time += controls.seconds;
            if s.frame_time >= 0.5 {
                s.fps = (s.frames as f32 / s.frame_time).round() as u32;
                s.frames = 0;
                s.frame_time = 0.0;
            }

            let pressed = |key: &str| controls.keys_pressed.iter().any(|k| k == key);
            let held = |key: &str| controls.keys_held.iter().any(|k| k == key);
            if pressed("KeyL") && (controls.gameplay || controls.panel_open) {
                let _ = panel::toggle();
            }
            let mut rebuilt = false;
            if controls.gameplay && !controls.panel_open {
                if s.on[ZOOM] && held(ZOOM_KEYS[s.style[ZOOM].color].0) {
                    let scale = (0.35 / s.style[ZOOM].size).clamp(0.1, 1.0);
                    let _ = camera::set_view_scale(scale, scale);
                }
                if s.on[SPRINT] {
                    let _ = gameplay::set_control_modes(Some(gameplay::ControlModes {
                        toggle_sprint: false,
                        toggle_sneak: !s.style[SPRINT].back,
                        always_sprint: true,
                    }));
                }
            }
            if !controls.panel_open && controls.gameplay {
                if pressed("MouseLeft") {
                    s.left.push_back(s.time);
                }
                if pressed("MouseRight") {
                    s.right.push_back(s.time);
                }
                // Menu fermé depuis une autre page (Échap ou L) : revenir à la grille.
                if s.view != View::Menu {
                    if s.drag.take().is_some() {
                        save(s);
                    }
                    s.view = View::Menu;
                    menu_page(s);
                    rebuilt = true;
                    s.hud_timer = 1.0;
                }
            }

            // Touches physiques : KeyW correspond à Z sur un clavier AZERTY.
            let keys: String = [("KeyW", 'Z'), ("KeyA", 'Q'), ("KeyS", 'S'), ("KeyD", 'D'), ("Space", '_')]
                .iter()
                .filter(|(key, _)| held(key))
                .map(|&(_, c)| c)
                .collect();
            if keys != s.keys {
                s.keys = keys;
                s.hud_timer = 1.0;
            }

            let mut changed = false;
            // Le menu est reconstruit à l'image qui suit le clic : budget de calcul limité.
            let mut redraw = DIRTY.replace(false);
            if redraw {
                s.drag = None;
                render_view(s);
                s.hud_timer = 0.0;
            }
            for event in &controls.events {
                changed |= click(s, &event.id);
                DIRTY.set(true);
            }
            if !redraw && DIRTY.get() {
                redraw = true;
            } else if !redraw && s.view == View::Editor && controls.panel_open {
                drag(s, controls.pointer, pressed("MouseLeft"), held("MouseLeft"));
            }
            if changed {
                // L'intensité ou l'activation de Beau a pu changer.
                if s.on[BEAU] {
                    apply_look(s);
                }
                save(s);
            }

            if s.on[COORDS] {
                if let Ok(Some(frame)) = gameplay::read_frame() {
                    s.coords = Some((frame.eye.x, frame.eye.y - 1.62, frame.eye.z));
                }
            }

            // Le menu et le HUD ne sont jamais reconstruits dans la même image (budget limité).
            s.hud_timer += controls.seconds;
            if s.hud_timer >= 0.1 && !redraw && !rebuilt {
                s.hud_timer = 0.0;
                draw_hud(s);
            }

            if !rebuilt {
                draw_cosmetics(s);
            }

            if s.on[HITBOX] && !controls.panel_open && !rebuilt {
                draw_hitboxes(s.style[HITBOX]);
            }
        });
    }
}

mod_api::bindings::export!(Idrox with_types_in mod_api::bindings);
