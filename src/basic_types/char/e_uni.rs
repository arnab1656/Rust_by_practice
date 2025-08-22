// Make it work, don't modify `implicitly_ret_unit` !
#![allow(unused_variables)]

pub fn main() {
    let _v: () = (); // a unit tuple with size 0 Bytes

    let v: (i32, i32) = (2, 3);
    assert_eq!(_v, implicitly_ret_unit());

    println!("Success!");
}

fn implicitly_ret_unit() {
    println!(
        "I will return a () as nothing is returned,in rust this ---> () means unit type variable with zero Size"
    );
}

// Don't use this one
fn explicitly_ret_unit() -> () {
    println!("I will return a ()");
}
