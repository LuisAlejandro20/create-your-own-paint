use byop::vec2::Vec2;

fn main() {
    let a = Vec2 { x: 3.0, y: 4.0 };
    println!("{a:?}");
    match a.normalize() {
        Ok(n) => println!("a normalized = {n}"),
        Err(e) => println!("error: {e}")
    }
}
