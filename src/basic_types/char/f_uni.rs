use std::mem::size_of_val;

pub fn main() {
    let unit: () = ();

    println!("size of unit = {}", size_of_val(&unit));

    if size_of_val(&unit) == 0 {
        println!("The Size of the unit Type variable  is Zero")
    }
    assert!(size_of_val(&unit) == 0);

    println!("Success!");
}
