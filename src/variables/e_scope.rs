pub fn main() {
    let x: i32 = 5;
    {
        let x: i32 = 12;
        assert_eq!(x, 12);

        println!("The scope wiht the x as {} is running ", x);
    }

    assert_eq!(x, 5);

    println!("The scope wiht the x as {} is running ", x);

    let x = 42;
    println!("The value of x must be 42 and it is ====> {}", x);
}
