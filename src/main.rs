use std::{collections::HashMap, vec};

fn main() {
    struct Row {
        id: u32,
        name: String,
        age: u8,
    }

    struct Table {
        rows: Vec<Row>,
    }

    let mut tables: HashMap<String, Table> = HashMap::new();

    tables.insert(String::from("users"), Table { rows: Vec::new() });

    println!("{}", tables.len());
}
