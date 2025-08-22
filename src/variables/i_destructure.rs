pub fn main() {
    let (x, y);

    //_We can destructure data into typle and array also...

    (x, ..) = (5, 6);
    [.., y] = [10, 12];

    //_Fill the blank to make the code work
    assert_eq!([x, y], [5, 12]);

    println!("Success!");
}
