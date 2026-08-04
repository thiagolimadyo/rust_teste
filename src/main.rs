#[derive(Debug)]
struct Product {
    id: String,
    name: String,
}
impl Product {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.to_owned(),
            name: name.to_owned(),
        }
    }
}

fn main() {
    let mouse = Product::new("1", "Corsair X");
    println!("\nID: {} | NAME: {}", mouse.id, mouse.name);
}
