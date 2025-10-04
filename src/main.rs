fn main() {
    println!("Hello, world!");

    println!("My name is Joseph Chikeme");

    print!("currently learning Rust");

    print!(" Using print vs println");

    let x: i32 = 1_337;
    println!("The value of x is: {x}");
    let x: i16 = 1_337;
    println!("The value of x is: {x}");


    let y: f32 = 13.3367;
    let y_floor = y.floor();
    println!("The value of y is: {y:.2}");
    println!("The value of y is: {y_floor:.2}");
    println!("The value of y is: {y:.2}");

    let with_milk = true;
    let with_sugar = false;
    println!("Do I take my coffee with milk? {with_milk}");
    println!("Do I take my coffee with sugar? {with_sugar}");

    let is_acceptable_coffee = with_milk || with_sugar;
    println!("Is this an acceptable coffee? {is_acceptable_coffee}");

    let is_my_type_of_coffee = with_milk && with_sugar;
    println!("Is this my type of coffee? {is_my_type_of_coffee}");

    let little_numbers: [i8; 5] = [1, 2, 3, 4, 5];
    println!("The first little number is: {little_numbers:?}");

    let tuple_value: (i32, f64, u8, bool) = (500, 6.4, 1, true);
    let (_x, y, _z, a ) = tuple_value;
    println!("The value of y is: {y} and a is: {a}");

    let dynamic_array = vec![1, 2, 3, 4, 5];
    println!("The dynamic array is: {dynamic_array:?}");
}
