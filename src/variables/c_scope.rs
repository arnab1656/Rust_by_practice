pub fn main() {
    let x: i32 = 10;
    {
        let y: i32 = 5;
        println!("The value of x is {} and value of y is {}", x, y);
    }

    {
        let z: i32 = 50;
        println!("the value of the x is {} and the z is {}", x, z)
    }
    println!("The value of x is {}", x);
}
