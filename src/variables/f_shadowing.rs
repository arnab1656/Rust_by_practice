pub fn main() {
    let mut x: i32 = 1;
    x = 7;

    // Shadowing and re-binding
    // let mut x: i32 = x;

    x += 3;
    println!("x = {}", x);

    let _y = 4;
    // Shadowing
    let _y: &str = "I can also be bound to text!";

    println!("Success!");
}
