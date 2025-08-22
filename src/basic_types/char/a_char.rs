use std::mem::size_of_val;
pub fn main() {
    let c1: char = 'a';
    assert_eq!(size_of_val(&c1), 4);

    let c2: char = '中';
    assert_eq!(size_of_val(&c2), 4);

    println!("Success on the char a and 中 !");
}
