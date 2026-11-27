#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(unused)]

mod solui;
use crate::solui::Callback;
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

    fn addItem(&mut self, name: String, qty: Option<u32>, cat: Option<Category>) {
        let q = qty.unwrap_or(1);
        if let Some(existing) = self.stock.get_mut(&name) {
            *existing += q;
            for item in &mut self.items {
                if item.name == name {item.quantity += q;}
            }
        } else {
            let item = Item {name: name.clone(), quantity: q, category: cat.unwrap_or(Category::Misc)};
            self.items.push(item);
            self.stock.insert(name, q);
        }
    }

    fn removeItem(&mut self, name: String, qty: Option<u32>) {
        let q = qty.unwrap_or(1);
        if let Some(existing) = self.stock.get_mut(&name) {
            *existing -= q;
            if *existing <= 0 {self.stock.remove(&name);}
        }
        if let Some(index) = self.items.iter().position(|i| *i.name == name) {
            self.items[index].quantity -= q;
            if self.items[index].quantity <= 0 {self.items.swap_remove(index);}
        }
    }

    fn formatItems(&self) -> String {
        let mut result: String = String::from("");
        for item in &self.items {
            result += &(item.name.clone() + &String::from(": ") + &item.quantity.to_string() + &String::from("\n"));
        }
        return result;
    }
}

fn main() -> tetra::Result {
    let mut warehouse = Warehouse::new();
    warehouse.addItem(String::from("Screwdrivers"), Some(5), Some(Category::Tools));

    let printItems = move |_: &mut tetra::Context| {
        println!("{}", warehouse.formatItems());
    };
    
    use solui::ItemTypes::*;
    let mut gState = solui::GameState::new().setTitle(String::from("Warehouse Manager"));

    let mainWindowBox = solui::newElement!(gState, vec![10.0, 60.0, 780.0, 530.0], radius = 10.0, hollow = 2.0);
    solui::newElement!(gState, vec![250.0, 350.0, 300.0, 200.0], radius = 5.0, hollow = 2.0);
    solui::newElement!(gState, vec![400.0, 200.0, 50.0, 50.0], text = "My Warehouse:".to_string(), itemType = Text);
    solui::newElement!(gState, vec![10.0, 10.0, 130.0, 40.0], text = "i'm a button".to_string(), itemType = Button);
    solui::newElement!(gState, vec![330.0, 250.0, 140.0, 40.0], text = "Show Items".to_string(), itemType = Button);

    solui::start(gState)
}