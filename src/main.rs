#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(unused)]

mod solui;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::collections::HashMap;

#[derive(Debug)]
enum Category {
    Electronics,
    Clothes,
    Tools,
    Misc,
}

#[derive(Debug)]
struct Item {
    name: String,
    quantity: u32,
    category: Category,
}

#[derive(Debug)]
struct Warehouse {
    items: Vec<Item>,
    stock: HashMap<String, u32>,
}

impl Warehouse {
    fn new() -> Warehouse {
        Warehouse {
            items: Vec::new(),
            stock: HashMap::new(),
        }
    }

    fn addItem(&mut self, name: String, qty: Option<u32>, cat: Option<Category>) -> Result<String, String> {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(String::from("Please enter an item name."));
        }
        let q = qty.unwrap_or(1);
        let key = name.to_lowercase();

        if let Some(existing) = self.stock.get_mut(&key) {
            *existing = existing.saturating_add(q);
            for item in &mut self.items {
                if item.name.to_lowercase() == key {
                    item.quantity = item.quantity.saturating_add(q);
                }
            }
        } else {
            let item = Item { name: name.clone(), quantity: q, category: cat.unwrap_or(Category::Misc) };
            self.items.push(item);
            self.stock.insert(key, q);
        }
        Ok(format!("Added {} x {}", q, name))
    }

    fn removeItem(&mut self, name: String, qty: Option<u32>) -> Result<String, String> {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(String::from("Please enter an item name."));
        }
        let q = qty.unwrap_or(1);
        let key = name.to_lowercase();

        let have = match self.stock.get(&key) {
            Some(h) => *h,
            None => return Err(format!("'{}' is not in the warehouse.", name)),
        };
        if q > have {
            return Err(format!("Only {} x {} in stock.", have, name));
        }

        if q == have {
            self.stock.remove(&key);
            self.items.retain(|i| i.name.to_lowercase() != key);
        } else {
            if let Some(s) = self.stock.get_mut(&key) {
                *s -= q;
            }
            for item in &mut self.items {
                if item.name.to_lowercase() == key {
                    item.quantity -= q;
                }
            }
        }
        Ok(format!("Removed {} x {}", q, name))
    }

    fn formatItems(&self) -> String {
        if self.items.is_empty() {
            return String::from("The warehouse is empty.");
        }
        const MAX_LINES: usize = 13;
        let mut result = String::new();
        for item in self.items.iter().take(MAX_LINES) {
            result += &format!("{}: {}\n", item.name, item.quantity);
        }
        if self.items.len() > MAX_LINES {
            result += &format!("...and {} more", self.items.len() - MAX_LINES);
        }
        result
    }
}

fn parseQty(s: &str) -> Result<Option<u32>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    match s.parse::<u32>() {
        Ok(0) => Err(String::from("Quantity must be at least 1.")),
        Ok(n) => Ok(Some(n)),
        Err(_) => Err(String::from("Quantity must be a whole number.")),
    }
}

#[derive(Clone, Copy)]
struct Ids {
    name: usize,
    qty: usize,
    status: usize,
    list: usize,
    listBox: usize,
}

fn finish(cmds: &mut solui::Commands, ids: Ids, warehouse: &Warehouse, result: Result<String, String>) {
    match result {
        Ok(msg) => {
            cmds.setText(ids.status, msg);
            cmds.setColor(ids.status, 120, 255, 120);
            cmds.setText(ids.name, "");
            cmds.setText(ids.qty, "");
        }
        Err(msg) => {
            cmds.setText(ids.status, msg);
            cmds.setColor(ids.status, 255, 110, 110);
        }
    }
    cmds.setText(ids.list, warehouse.formatItems());
}

fn main() -> tetra::Result {
    let warehouse = Rc::new(RefCell::new(Warehouse::new()));
    let listVisible = Rc::new(Cell::new(false));

    use solui::ItemTypes::*;
    let mut gState = solui::GameState::new().setTitle(String::from("Warehouse Manager"));

    solui::newElement!(gState, vec![10.0, 10.0, 780.0, 580.0], radius = 10.0, hollow = 2.0);
    solui::newElement!(gState, vec![400.0, 35.0, 50.0, 50.0], text = "Warehouse Manager".to_string(), itemType = Text);

    let nameInput = solui::newElement!(gState, vec![30.0, 65.0, 300.0, 40.0], text = "Item name".to_string(), itemType = TextInput);
    let qtyInput = solui::newElement!(gState, vec![345.0, 65.0, 180.0, 40.0], text = "Quantity (default 1)".to_string(), itemType = TextInput);

    let status = solui::newElement!(gState, vec![30.0, 170.0, 50.0, 30.0], text = "Enter a name and quantity, then press Add or Remove.".to_string(), itemType = TextBlock);
    let listBox = solui::newElement!(gState, vec![20.0, 215.0, 760.0, 365.0], radius = 5.0, hollow = 2.0, hidden = true);
    let list = solui::newElement!(gState, vec![35.0, 225.0, 50.0, 50.0], text = warehouse.borrow().formatItems(), itemType = TextBlock, hidden = true);

    let ids = Ids { name: nameInput, qty: qtyInput, status: status, list: list, listBox: listBox };

    let wh = Rc::clone(&warehouse);
    let addFn = move |_: &mut tetra::Context, cmds: &mut solui::Commands| {
        let name = cmds.getText(ids.name);
        let qtyText = cmds.getText(ids.qty);
        let result = parseQty(&qtyText).and_then(|q| wh.borrow_mut().addItem(name, q, None));
        finish(cmds, ids, &wh.borrow(), result);
    };

    let wh = Rc::clone(&warehouse);
    let removeFn = move |_: &mut tetra::Context, cmds: &mut solui::Commands| {
        let name = cmds.getText(ids.name);
        let qtyText = cmds.getText(ids.qty);
        let result = parseQty(&qtyText).and_then(|q| wh.borrow_mut().removeItem(name, q));
        finish(cmds, ids, &wh.borrow(), result);
    };

    let wh = Rc::clone(&warehouse);
    let vis = Rc::clone(&listVisible);
    let showFn = move |_: &mut tetra::Context, cmds: &mut solui::Commands| {
        let show = !vis.get();
        vis.set(show);
        cmds.setHidden(ids.list, !show);
        cmds.setHidden(ids.listBox, !show);
        cmds.setText(ids.list, wh.borrow().formatItems());
    };

    solui::newElement!(gState, vec![30.0, 115.0, 140.0, 40.0], text = "Add".to_string(), itemType = Button, func = Box::new(addFn));
    solui::newElement!(gState, vec![185.0, 115.0, 140.0, 40.0], text = "Remove".to_string(), itemType = Button, func = Box::new(removeFn));
    solui::newElement!(gState, vec![340.0, 115.0, 185.0, 40.0], text = "Show / Hide All".to_string(), itemType = Button, func = Box::new(showFn));

    solui::start(gState)
}