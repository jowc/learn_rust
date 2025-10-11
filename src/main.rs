fn color_to_number(color: &str) {
    match color {
        "red" => println!("color code is: 1"),
        "green" => println!("color code is: 2"),
        "blue" => println!("color code is: 3"),
        _ => println!("color code is: 0"),
    }
}

fn factorial(number: u32) {
    let mut sum = 1;
    let mut count = 0;

    for _ in 1..number {
        if sum == 1 {
            count += 1;
            sum = number * (number - count);
        } else {
            sum *= number - count;
        }
        
        count += 1;
    }

    println!("factorial of {number}: {sum}")
}

fn main() {
    color_to_number("blue");

    factorial(5);
}
