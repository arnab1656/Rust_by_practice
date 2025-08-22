pub fn main() {
    let (mut x, y) = (2, 3); // At destrucutre we dont need to give type it implicityly get the type on own.
    x += 2;

    assert_eq!(x, 4);
    assert_eq!(y, 3);

    println!("Success! On destrucutre");
}
