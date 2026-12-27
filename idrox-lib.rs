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
const NAMES: [&str; COUNT] = ["CPS", "FPS", "Ping", "Coords", "Touches", "Heure", "Hitbox", "Fullbright", "Beau", "Zoom C", "Sprint", "Viseur", "Armure", "Hotbar", "Halo", "Couronne", "Trainee"];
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
const SHAPES: [&str; 3] = ["Rond", "Carre", "Losange"];
const ROND: &[(i32, i32, i32, i32)] = &[(7, 0, 6, 1), (5, 1, 2, 1), (13, 1, 2, 1), (3, 2, 2, 1), (15, 2, 2, 1), (2, 3, 1, 2), (17, 3, 1, 2), (1, 5, 1, 2), (18, 5, 1, 2), (0, 7, 1, 6), (19, 7, 1, 6), (1, 13, 1, 2), (18, 13, 1, 2), (2, 15, 1, 2), (17, 15, 1, 2), (3, 17, 2, 1), (15, 17, 2, 1), (5, 18, 2, 1), (13, 18, 2, 1), (7, 19, 6, 1)];
const CARRE: &[(i32, i32, i32, i32)] = &[(0, 0, 20, 1), (0, 1, 1, 19), (19, 1, 1, 19), (1, 19, 18, 1)];
const LOSANGE: &[(i32, i32, i32, i32)] = &[(9, 0, 2, 1), (8, 1, 1, 1), (11, 1, 1, 1), (7, 2, 1, 1), (12, 2, 1, 1), (6, 3, 1, 1), (13, 3, 1, 1), (5, 4, 1, 1), (14, 4, 1, 1), (4, 5, 1, 1), (15, 5, 1, 1), (3, 6, 1, 1), (16, 6, 1, 1), (2, 7, 1, 1), (17, 7, 1, 1), (1, 8, 1, 1), (18, 8, 1, 1), (0, 9, 1, 2), (19, 9, 1, 2), (1, 11, 1, 1), (18, 11, 1, 1), (2, 12, 1, 1), (17, 12, 1, 1), (3, 13, 1, 1), (16, 13, 1, 1), (4, 14, 1, 1), (15, 14, 1, 1), (5, 15, 1, 1), (14, 15, 1, 1), (6, 16, 1, 1), (13, 16, 1, 1), (7, 17, 1, 1), (12, 17, 1, 1), (8, 18, 1, 1), (11, 18, 1, 1), (9, 19, 2, 1)];
const HALO: usize = 14;
const CROWN: usize = 15;
const TRAIL: usize = 16;
const CATEGORIES: [(&str, &[usize]); 4] = [
    ("Tout", &[1, 0, 2, 3, 4, 12, 5, 11, 6, 7, 8, 9, 10, 13, 14, 15, 16]),
    ("Ecran", &[1, 0, 2, 3, 4, 12, 5, 11]),
    ("Jeu", &[6, 7, 8, 9, 10, 13]),
    ("Cosmetiques", &[14, 15, 16]),
];
const ICONS: [&str; COUNT] = [
    "iron_sword", "clock", "ender_pearl", "compass", "lever", "clock", "armor_stand", "torch",
    "painting", "spyglass", "feather", "arrow", "diamond_chestplate", "chest", "glowstone_dust",
    "golden_helmet", "blaze_powder",
];
thread_local!(static PATH: RefCell<VecDeque<(f32, f32, f32)>> = RefCell::new(VecDeque::new()));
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
const PALETTE: [(&str, [f32; 3]); 8] = [
    ("Blanc", [1.0, 1.0, 1.0]),
    ("Rouge", [1.0, 0.25, 0.25]),
    ("Orange", [1.0, 0.6, 0.1]),
    ("Jaune", [1.0, 0.95, 0.2]),
    ("Vert", [0.3, 0.95, 0.35]),
    ("Cyan", [0.2, 0.9, 1.0]),
    ("Bleu", [0.35, 0.55, 1.0]),
    ("Violet", [0.75, 0.4, 1.0]),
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
    format!(
        r#"{{"{name}":{{"type":"image","texture":"textures/ui/White","color":{color},"alpha":{alpha},"size":[{w},{h}],"offset":[{x},{y}],"anchor_from":"top_left","anchor_to":"top_left","layer":{layer}}}}}"#
    )
}

fn label(name: &str, x: i32, y: i32, text: &str) -> String {
    format!(
        r#"{{"{name}":{{"type":"label","text":"{text}","color":[1,1,1],"offset":[{x},{y}],"anchor_from":"top_left","anchor_to":"top_left","layer":5}}}}"#
    )
}

/// Texte centré horizontalement dans sa carte.
fn centered(name: &str, y: i32, text: &str) -> String {
    format!(
        r#"{{"{name}":{{"type":"label","text":"{text}","color":[1,1,1],"offset":[0,{y}],"anchor_from":"top_middle","anchor_to":"top_middle","layer":5}}}}"#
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
        page.rect(0, 220, 460, 42, "[0.08,0.05,0.14]", 0.92, 1);
        page.rect(106, 36, 1, 220, "[0.6,0.45,1]", 0.6, 2);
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

/// Menu à cartes : catégories en haut, pages de six, actions à gauche.
fn menu_page(s: &State) {
    let mut page = window("IDROX CLIENT");
    let (category, number) = ((s.tab / 10) % CATEGORIES.len(), s.tab % 10);
    for (c, (name, _)) in CATEGORIES.iter().enumerate() {
        let alpha = if c == category { 0.45 } else { 0.14 };
        page.text_button(&format!("cat-{c}"), 110 + c as i32 * 87, 36, 83, name, alpha);
    }
    let list = CATEGORIES[category].1;
    let pages = list.len().div_ceil(6);
    let number = number.min(pages - 1);
    let mut bindings = Vec::new();
    for (slot, &i) in list.iter().skip(number * 6).take(6).enumerate() {
        let x = 110 + (slot as i32 % 3) * 116;
        let y = 62 + (slot as i32 / 3) * 100;
        let on = s.on[i];
        page.rect(x, y, 111, 95, "[0.6,0.45,1]", 0.14, 2);
        page.items.push(format!(
            r##"{{"ic{i}":{{"type":"custom","renderer":"inventory_item_renderer","size":[24,24],"offset":[{},{}],"anchor_from":"top_left","anchor_to":"top_left","layer":5,"bindings":[{{"binding_name":"#i{i}","binding_name_override":"#item_renderer_data"}}]}}}}"##,
            x + 43,
            y + 6
        ));
        bindings.push(format!(r##""#i{i}":{{"item":{{"identifier":"minecraft:{}","metadata":0}}}}"##, ICONS[i]));
        page.label(x + 6, y + 36, NAMES[i]);
        page.text_button(&format!("set-{i}"), x + 5, y + 48, 101, "Options", 0.14);
        let (text, color) = if on { ("Active", "[0.55,0.3,0.95]") } else { ("Desactive", "[0.3,0.27,0.38]") };
        page.click(&format!("on-{i}"), x + 5, y + 71, 101, 19, &[
            rect("bg", 0, 0, 101, 19, color, 1.0, 3),
            centered("t", 6, text),
        ]);
    }
    page.text_button("editor", 8, 62, 94, "Placer le HUD", 0.3);
    page.text_button("reset-all", 8, 86, 94, "Reinitialiser", 0.14);
    page.label(12, 120, "Menu : L");
    page.label(12, 134, &format!("Zoom : {}", ZOOM_KEYS[s.style[ZOOM].color].1));
    if number > 0 {
        page.text_button("pg-0", 8, 232, 44, "<", 0.2);
    }
    if number + 1 < pages {
        page.text_button("pg-1", 58, 232, 44, ">", 0.2);
    }
    page.label(12, 218, &format!("Page {}/{pages}", number + 1));
    page.publish_with(Some((460, 262)), &bindings);
}

/// Page de réglages d'un module.
fn settings_page(s: &State, i: usize) {
    let style = s.style[i];
    let mut page = window(&format!("Réglages : {}", NAMES[i]));
    if ![BEAU, ZOOM, SPRINT, FULLBRIGHT, ARMURE, HOTBAR].contains(&i) {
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
    if i == HOTBAR {
        page.label(16, 50, &format!("Forme : {}", SHAPES[style.color % 3]));
        page.text_button("shape", 150, 44, 90, "Changer", 0.2);
    }
    if i != SPRINT && i != FULLBRIGHT && i != HOTBAR {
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
            items.push(rect("ch0", cx - 2 - len, cy, len, 1, &color, 1.0, 6));
            items.push(rect("ch1", cx + 3, cy, len, 1, &color, 1.0, 6));
            items.push(rect("ch2", cx, cy - 2 - len, 1, len, &color, 1.0, 6));
            items.push(rect("ch3", cx, cy + 3, 1, len, &color, 1.0, 6));
        }
        if s.on[HOTBAR] {
            let shape = [ROND, CARRE, LOSANGE][s.style[HOTBAR].color % 3];
            let selected = match player_state::read_selected_slot() {
                Ok(Some(held)) => i32::from(held.slot),
                _ => -1,
            };
            let left = width as i32 / 2 - 90;
            let top = height as i32 - 21;
            for slot in 0..9 {
                let color = if slot == selected { "[1,1,1]" } else { "[0.6,0.4,1]" };
                for (k, &(x, y, w, h)) in shape.iter().enumerate() {
                    items.push(rect(&format!("hb{slot}_{k}"), left + slot * 20 + x, top + y, w, h, color, 1.0, 1));
                }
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
    match s.view {
        View::Menu => menu_page(s),
        View::Settings(i) => settings_page(s, i),
        View::Editor => editor_page(s),
    }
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
        ("shape", _, Some(i)) => {
            s.style[i].color = (s.style[i].color + 1) % SHAPES.len();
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

/// Cosmétiques dessinés autour de soi : visibles seulement par toi, en vue à la 3e personne.
fn draw_cosmetics(s: &State) {
    if !(s.on[HALO] || s.on[CROWN] || s.on[TRAIL]) {
        return;
    }
    let Ok(Some(world)) = player_state::read_world() else { return };
    let (x, y, z) = world.position;
    let line = |i: usize, points: Vec<Vector3>| {
        let c = PALETTE[s.style[i].color].1;
        Line {
            points,
            width: 2.0 * s.style[i].size,
            color: Rgba { r: c[0], g: c[1], b: c[2], a: 1.0 },
            pattern: LinePattern::Solid,
        }
    };
    let ring = |radius: f32, height: f32, spike: f32| -> Vec<Vector3> {
        (0..=16)
            .map(|k| {
                let a = k as f32 * std::f32::consts::TAU / 16.0;
                let up = if k % 2 == 1 { spike } else { 0.0 };
                Vector3 { x: x + radius * a.cos(), y: y + height + up, z: z + radius * a.sin() }
            })
            .collect()
    };
    let mut lines = Vec::new();
    if s.on[HALO] {
        lines.push(line(HALO, ring(0.35, 2.25, 0.0)));
    }
    if s.on[CROWN] {
        lines.push(line(CROWN, ring(0.28, 1.88, 0.0)));
        lines.push(line(CROWN, ring(0.28, 1.95, 0.15)));
    }
    if s.on[TRAIL] {
        PATH.with(|path| {
            let mut path = path.borrow_mut();
            if path.back().is_none_or(|&(a, b, c)| (a - x).abs() + (b - y).abs() + (c - z).abs() > 0.25) {
                path.push_back((x, y, z));
            }
            while path.len() > 24 {
                path.pop_front();
            }
            if path.len() > 1 {
                let points = path.iter().map(|&(a, b, c)| Vector3 { x: a, y: b + 0.4, z: c }).collect();
                lines.push(line(TRAIL, points));
            }
        });
    }
    let _ = render::draw_lines(&lines);
}

/// Cube unité parcouru d'un seul trait, réutilisé pour toutes les hitbox.
fn cube_geometry() -> Option<Handle> {
    const PATH: [(u8, u8, u8); 16] = [
        (0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1), (0, 0, 0), (0, 1, 0), (1, 1, 0), (1, 0, 0),
        (1, 1, 0), (1, 1, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1), (0, 0, 1), (0, 1, 1), (0, 1, 0),
    ];
    let vertices = PATH
        .iter()
        .map(|&(x, y, z)| Vertex {
            position: (f32::from(x), f32::from(y), f32::from(z)),
            color: (1.0, 1.0, 1.0, 1.0),
            uv: (0.0, 0.0),
            data: (0.0, 0.0, 0.0, 0.0),
        })
        .collect();
    drawing::create_geometry(&GeometrySpec::Line(Polyline { vertices, closed: false })).ok()
}

/// Contours testés en profondeur : rien n'est visible à travers les murs.
fn draw_hitboxes(cube: Handle, style: Style) {
    let Ok(actors) = player_state::read_actors_limited(MAX_HITBOXES as u32) else {
        return;
    };
    let mut draws = Vec::new();
    for actor in actors.iter().map(|observed| &observed.actor) {
        for b in actor.boxes.iter().take(1) {
            draws.push(Instance {
                geometry: cube,
                material: None,
                clip: None,
                params: Vec::new(),
                anchor: Anchor::World(WorldAnchor {
                    dimension: actor.dimension,
                    origin: (f64::from(b.min.0), f64::from(b.min.1), f64::from(b.min.2)),
                }),
                transform: Transform {
                    translation: (0.0, 0.0, 0.0),
                    rotation: (0.0, 0.0, 0.0, 1.0),
                    scale: (b.max.0 - b.min.0, b.max.1 - b.min.1, b.max.2 - b.min.2),
                },
                tint: (PALETTE[style.color].1[0], PALETTE[style.color].1[1], PALETTE[style.color].1[2], 1.0),
                depth: Depth::Test,
                blend: Blend::Premultiplied,
                width: 2.0 * style.size,
                width_mode: WidthMode::Pixels,
                join: Join::Miter,
                cap: Cap::Butt,
            });
        }
    }
    let _ = drawing::replace_frame_group("hitbox", &draws);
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
            menu_page(s);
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
            let mut redraw = false;
            for event in &controls.events {
                changed |= click(s, &event.id);
                redraw = true;
            }
            if redraw {
                s.drag = None;
                render_view(s);
                s.hud_timer = 1.0;
            } else if s.view == View::Editor && controls.panel_open {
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
                if s.cube.is_none() {
                    s.cube = cube_geometry();
                }
                if let Some(cube) = s.cube {
                    draw_hitboxes(cube, s.style[HITBOX]);
                }
            }
        });
    }
}

mod_api::bindings::export!(Idrox with_types_in mod_api::bindings);
