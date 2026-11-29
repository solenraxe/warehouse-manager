#![allow(dead_code)]
#![allow(non_snake_case)]

use std::collections::HashMap;

use tetra::graphics::text::{Font, Text};
use tetra::graphics::mesh::{GeometryBuilder, Mesh, ShapeStyle, BorderRadii};
use tetra::graphics::{self, Color, Rectangle, Texture, DrawParams};
use tetra::input::{self, Key, MouseButton};
use tetra::math::Vec2;
use tetra::window;
use tetra::{Context, ContextBuilder, State};

pub type Callback = Box<dyn FnMut(&mut Context, &mut Commands)>;

pub enum Command {
    SetText(usize, String),
    SetHidden(usize, bool),
    SetColor(usize, Color),
}
#[derive(Default)]
pub struct Commands {
    queue: Vec<Command>,
    values: HashMap<usize, String>,
}
impl Commands {
    pub fn setText(&mut self, id: usize, text: impl Into<String>) {
        self.queue.push(Command::SetText(id, text.into()));
    }
    pub fn setHidden(&mut self, id: usize, hidden: bool) {
        self.queue.push(Command::SetHidden(id, hidden));
    }
    pub fn setColor(&mut self, id: usize, r: u8, g: u8, b: u8) {
        self.queue.push(Command::SetColor(id, Color::rgb8(r, g, b)));
    }

    pub fn getText(&self, id: usize) -> String {
        self.values.get(&id).cloned().unwrap_or_default()
    }
}

fn noFunctionWarning(_ctx: &mut Context, _cmds: &mut Commands) {
    println!("No function was set for this button!");
}

#[derive(Clone)]
pub struct Coords {x: f32, y: f32, w: f32, h: f32,}
impl Coords {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Coords { Coords {x: x, y: y, w: w, h: h} }
}

fn loadFont(ctx: &mut Context) -> Font {
    Font::vector(ctx, "./resources/ComicSans.ttf", 18.0).expect("REASON")
}

fn textSize(ctx: &mut Context, text: &mut Text) -> (f32, f32) {
    match text.get_bounds(ctx) {
        Some(b) => (b.width, b.height),
        None => (0.0, 18.0),
    }
}

pub enum ItemTypes {
    Rect,
    Button,
    Text,
    TextBlock,
    TextInput,
}
struct ElementConstr {
    coords: Coords,
    color: Color,
    radius: Option<f32>,
    hollow: Option<f32>,
    itemType: ItemTypes,
    hidden: bool,
    text: Option<String>,
    func: Option<Callback>,
}

struct Element {
    pos: Vec2<f32>,
    mesh: Mesh,
    rect: Rectangle,
    color: Color,
    hidden: bool,
    clickable: bool,
}
impl Element {
    fn new(ctx: &mut Context, coords: Coords, hollow: Option<f32>, radius: Option<f32>, color: Color, hid: bool) -> Element {
        let rect = Rectangle {x: coords.x, y: coords.y, width: coords.w, height: coords.h};
        let style = match hollow {
            Some(width) => ShapeStyle::Stroke(width),
            None => ShapeStyle::Fill,
        };
        let mesh = match radius {
            Some(rad) => Mesh::rounded_rectangle(ctx, style, rect, BorderRadii::new(rad)),
            None => Mesh::rectangle(ctx, style, rect),
        };
        Element {
            pos: Vec2::new(coords.x, coords.y),
            mesh: mesh.expect("REASON"),
            rect: rect,
            color: color,
            hidden: hid,
            clickable: false,
        }
    }

    fn draw(&self, ctx: &mut Context) {
        if self.hidden {return;}
        let mut params = DrawParams::new();
        params.color = self.color;
        self.mesh.draw(ctx, params);
    }
}

pub trait UiElement {
    fn element(&self) -> &Element;
    fn mutElem(&mut self) -> &mut Element;
    fn draw(&mut self, ctx: &mut Context) {
        self.element().draw(ctx);
    }
    fn checkClick(&self, ctx: &mut Context) -> bool {
        let e = self.element();
        if e.hidden || !e.clickable {return false;}
        let m = input::get_mouse_position(ctx).round();
        let r = e.rect;
        (r.x <= m.x) && (r.x+r.width >= m.x) && (r.y <= m.y) && (r.y+r.height >= m.y)
    }
    fn runFunc(&mut self, _ctx: &mut Context, _cmds: &mut Commands) {}

    fn setText(&mut self, _ctx: &mut Context, _text: String) {}
    fn setHidden(&mut self, hidden:bool) {
        self.mutElem().hidden = hidden;
    }
    fn setColor(&mut self, color: Color) {
        self.mutElem().color = color;
    }

    fn value(&self) -> Option<String> {None}
    fn isInput(&self) -> bool {false}
    fn setFocused(&mut self, _ctx: &mut Context, _focused: bool) {}
    fn handleInput(&mut self, _ctx: &mut Context) {}
}

pub struct Rect {
    base: Element,
}
impl Rect { 
    fn new(ctx: &mut Context, crds: Coords, hollow: Option<f32>, radius: Option<f32>, color: Color, hid: bool) -> Rect {
        Rect {base: Element::new(ctx, crds, hollow, radius, color, hid)}
    } 
}
impl UiElement for Rect {
    fn element(&self) -> &Element { &self.base }
    fn mutElem(&mut self) -> &mut Element { &mut self.base }
}

struct TextElement {
    base: Element,
    text: Text,
    anchor: Vec2<f32>,
    centered: bool,
    textPos: Vec2<f32>,
}
impl TextElement {
    fn new(ctx: &mut Context, coords: Coords, hid: bool, text: String, centered: bool) -> TextElement {
        let e = Element::new(ctx, coords.clone(), None, None, Color::rgb8(255, 255, 255), hid);
        let t = Text::new(text, loadFont(ctx));
        let mut te = TextElement {
            base: e,
            text: t,
            anchor: Vec2::new(coords.x, coords.y),
            centered: centered,
            textPos: Vec2::zero(),
        };
        te.reposition(ctx);
        te
    }
    fn reposition(&mut self, ctx: &mut Context) {
        if self.centered {
            let (w, h) = textSize(ctx, &mut self.text);
            self.textPos = Vec2::new(self.anchor.x-w/2.0, self.anchor.y-h/2.0);
        } else {
            self.textPos = self.anchor;
        }
    }
}
impl UiElement for TextElement { 
    fn element(&self) -> &Element { &self.base }
    fn mutElem(&mut self) -> &mut Element { &mut self.base }
    fn draw(&mut self, ctx: &mut Context) {
        if self.base.hidden {return;}
        let drawParams = DrawParams::new().position(self.textPos).color(self.base.color);
        self.text.draw(ctx, drawParams);
    }
    fn setText(&mut self, ctx: &mut Context, text: String) {
        self.text.set_content(text);
        self.reposition(ctx);
    }
 }

struct Button {
    base: Element,
    text: TextElement,
    func: Callback,
}
impl Button {
    fn new(ctx: &mut Context, coords: Coords, hid: bool, text: String, func: Option<Callback>) -> Button {
        let mut e = Element::new(ctx, coords.clone(), Some(2.0), Some(5.0), Color::rgb8(255, 255, 255), hid);
        e.clickable = true;
        let tPos = Coords {x: coords.x+coords.w/2.0, y: coords.y+coords.h/2.0, w: coords.w, h: coords.h};
        let t = TextElement::new(ctx, tPos, hid, text, true);
        let f: Callback = match func {Some(f) => f, None => Box::new(noFunctionWarning),};
        Button {base: e, text: t, func: f,}
    }
}
impl UiElement for Button { 
    fn element(&self) -> &Element { &self.base }
    fn mutElem(&mut self) -> &mut Element { &mut self.base }
    fn draw(&mut self, ctx: &mut Context) {
        if self.base.hidden {return;}
        self.base.draw(ctx);
        self.text.draw(ctx);
    }
    fn runFunc(&mut self, ctx: &mut Context, cmds: &mut Commands) { (self.func)(ctx, cmds); }
    fn setText(&mut self, ctx: &mut Context, text: String) {
        self.text.setText(ctx, text);
    }
    fn setHidden(&mut self, hid: bool) {
        self.base.hidden = hid;
        self.text.base.hidden = hid;
    }
    fn setColor(&mut self, color: Color) {
        self.base.color = color;
        self.text.base.color = color;
    }
}

struct TextInput {
    base: Element,
    text: Text,
    placeholder: String,
    value: String,
    focused: bool,
    maxLen: usize,
    textPos: Vec2<f32>,
}
impl TextInput {
    fn new(ctx: &mut Context, coords: Coords, hid: bool, placeholder: String) -> TextInput {
        let mut e = Element::new(ctx, coords.clone(), Some(2.0), Some(5.0), Color::rgb8(255, 255, 255), hid);
        e.clickable = true;
        let maxLen = (((coords.w - 16.0)/11.0) as usize).max(1);
        let mut ti = TextInput {
            base: e,
            text: Text::new(placeholder.clone(), loadFont(ctx)),
            placeholder: placeholder,
            value: String::new(),
            focused: false,
            maxLen: maxLen,
            textPos: Vec2::zero(),
        };
        ti.refresh(ctx);
        ti
    }
    fn refresh(&mut self, ctx: &mut Context) {
        let shown = if self.focused {
            format!("{}|", self.value)
        } else if self.value.is_empty() {
            self.placeholder.clone()
        } else {
            self.value.clone()
        };
        self.text.set_content(shown);
        let (_, h) = textSize(ctx, &mut self.text);
        let r = self.base.rect;
        self.textPos = Vec2::new(r.x+8.0, r.y+(r.height-h)/2.0);
    }
}
impl UiElement for TextInput {
    fn element(&self) -> &Element { &self.base }
    fn mutElem(&mut self) -> &mut Element { &mut self.base }
    fn draw(&mut self, ctx: &mut Context) {
        if self.base.hidden {return;}
        let border = if self.focused {Color::rgb8(255, 255, 255)} else {self.base.color};
        self.base.mesh.draw(ctx, DrawParams::new().color(border));
        let textColor = if self.value.is_empty() && !self.focused {
            Color::rgb8(130, 130, 130)
        } else {
            self.base.color
        };
        self.text.draw(ctx, DrawParams::new().position(self.textPos).color(textColor));
    }
    fn setText(&mut self, ctx: &mut Context, text: String) {
        self.value = text;
        self.refresh(ctx);
    }
    fn value(&self) -> Option<String> {
        Some(self.value.clone())
    }
    fn isInput(&self) -> bool {true}
    fn setFocused(&mut self, ctx: &mut Context, focused: bool) {
        self.focused = focused;
        self.refresh(ctx);
    }
    fn handleInput(&mut self, ctx: &mut Context) {
        let typed: String = input::get_text_input(ctx).unwrap_or("").to_string();
        let mut changed = false;
        for c in typed.chars() {
            if !c.is_control() && self.value.chars().count() < self.maxLen {
                self.value.push(c);
                changed = true;
            }
        }
        if input::is_key_pressed(ctx, Key::Backspace) {
            if self.value.pop().is_some() {
                changed = true;
            }
        }
        if changed {
            self.refresh(ctx);
        }
    }
}

pub struct GameState {
    pub elements: Vec<Box<dyn UiElement>>,
    pending: Vec<ElementConstr>,
    commands: Commands,
    focused: Option<usize>,
    title: String,
    size: Vec<i32>,
}
impl GameState {
    pub fn new() -> GameState {
        GameState {
            elements: Vec::new(),
            pending: Vec::new(),
            commands: Commands::default(),
            focused: None,
            title: String::from("My Solui Window"),
            size: vec![800, 600],
        }
    }
    pub fn setTitle(mut self, title: String) -> GameState {
        self.title = title;
        self
    }
    pub fn setSize(mut self, width: i32, height: i32) -> GameState {
        self.size = vec![width, height];
        self
    }

    pub fn commands(&mut self) -> &mut Commands { &mut self.commands }

    pub fn requestAdd(&mut self, crds: Vec<f32>, hollow: Option<f32>, radius: Option<f32>, color: Vec<u8>, hid: bool, iType: ItemTypes, text: Option<String>, func: Option<Callback>) -> usize {
        let constructor = ElementConstr {
            coords: Coords{x: crds[0], y: crds[1], w: crds[2], h: crds[3]},
            color: Color::rgb8(color[0], color[1], color[2]),
            hollow: hollow,
            radius: radius,
            hidden: hid,
            itemType: iType,
            func: func,
            text: text,
        };
        self.pending.push(constructor);
        self.elements.len()+self.pending.len()-1
    }

    fn addElement(&mut self, ctx: &mut Context) {
        for constr in self.pending.drain(..) {
            let text = constr.text.unwrap_or(String::from(""));
            let element: Box<dyn UiElement> = match constr.itemType {
                ItemTypes::Rect => Box::new(Rect::new(ctx, constr.coords, constr.hollow, constr.radius, constr.color, constr.hidden)),
                ItemTypes::Button => Box::new(Button::new(ctx, constr.coords, constr.hidden, text, constr.func)),
                ItemTypes::Text => Box::new(TextElement::new(ctx, constr.coords, constr.hidden, text, true)),
                ItemTypes::TextBlock => Box::new(TextElement::new(ctx, constr.coords, constr.hidden, text, false)),
                ItemTypes::TextInput => Box::new(TextInput::new(ctx, constr.coords, constr.hidden, text)),
                _ => Box::new(Rect::new(ctx, constr.coords, constr.hollow, constr.radius, constr.color, constr.hidden)),
            };
            self.elements.push(element);
            let last = self.elements.len()-1;
            self.elements[last].setColor(constr.color);
        }
    }

    fn applyCommands(&mut self, ctx: &mut Context) {
        for cmd in self.commands.queue.drain(..) {
            match cmd {
                Command::SetText(id, t) => {if let Some(e) = self.elements.get_mut(id) {e.setText(ctx, t);}}
                Command::SetHidden(id, h) => {if let Some(e) = self.elements.get_mut(id) {e.setHidden(h);}}
                Command::SetColor(id, c) => {if let Some(e) = self.elements.get_mut(id) {e.setColor(c);}}
            }
        }
    }
}
impl State for GameState {
    fn update(&mut self, ctx: &mut Context) -> tetra::Result<()> {
        if !self.pending.is_empty() {
            self.addElement(ctx);
        }
        if let Some(f) = self.focused {
            self.elements[f].handleInput(ctx);
        }
        if input::is_mouse_button_pressed(ctx, MouseButton::Left) {
            self.commands.values.clear();
            for (i, e) in self.elements.iter().enumerate() {
                if let Some(v) = e.value() {
                    self.commands.values.insert(i, v);
                }
            }
            let mut clickedInput: Option<usize> = None;
            for i in 0..self.elements.len() {
                if self.elements[i].checkClick(ctx) {
                    if self.elements[i].isInput() {
                        clickedInput = Some(i);
                    }
                    self.elements[i].runFunc(ctx, &mut self.commands);
                }
            }

            if clickedInput != self.focused {
                if let Some(old) = self.focused {
                    self.elements[old].setFocused(ctx, false);
                }
                if let Some(new) = clickedInput {
                    self.elements[new].setFocused(ctx, true);
                }
                self.focused = clickedInput;
            }
        }

        self.applyCommands(ctx);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> tetra::Result<()> {
        graphics::clear(ctx, Color::rgb8(0, 0, 0));
        for elem in &mut self.elements {
            elem.draw(ctx);
        }
        graphics::flush(ctx);
        Ok(())
    }
}

macro_rules! setField {
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; hollow = $v:expr) => {
        $hollow = Some($v);
    };
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; radius = $v:expr) => {
        $radius = Some($v);
    };
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; color = $v:expr) => {
        $color = $v;
    };
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; hidden = $v:expr) => {
        $hid = $v;
    };
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; itemType = $v:expr) => {
        $iType = $v;
    };
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; text = $v:expr) => {
        $text = Some($v);
    };
    ($hollow:ident, $radius:ident, $color:ident, $hid:ident, $iType:ident, $text: ident, $func: ident; func = $v:expr) => {
        $func = Some($v);
    };
}
pub(crate) use setField;

macro_rules! newElement {
    ($gState:expr, $coords:expr $(, $key:ident = $val:expr)*) => {{
        let mut hollow: Option<f32> = None;
        let mut radius: Option<f32> = None;
        let mut text: Option<String> = None;
        let mut function: Option<solui::Callback> = None;
        let mut color = vec![255, 255, 255];
        let mut hid = false;
        let mut iType = solui::ItemTypes::Rect;

        $(
            solui::setField!(hollow, radius, color, hid, iType, text, function; $key = $val);
        )*

        $gState.requestAdd($coords, hollow, radius, color, hid, iType, text, function)
    }}
}
pub(crate) use newElement;

fn setWorkingDir() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("resources").is_dir() {
                let _ = std::env::set_current_dir(dir);
            }
        }
    }
}

pub fn start(gState: GameState) -> tetra::Result {
    setWorkingDir();
    let mut binding = ContextBuilder::new(&gState.title, gState.size[0], gState.size[1]);
    let ctxBuild = binding.quit_on_escape(true).show_mouse(true);
    let mut ctx = ctxBuild.build().expect("REASON");
    ctx.run(|_| Ok(gState))
}