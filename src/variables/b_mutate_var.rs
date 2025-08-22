pub fn main() {
    let mut x = 1; // By defailt the variable in rust is immutable but we are muttating it by the keyword "mut"

    x += 2;
    assert_eq!(x, 3);
    println!("Success! we can mutate it by the keyword mut");
}
