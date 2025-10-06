fn main() {
   print_hello();

   let day = "Monday";

    match day {
         "Monday" => println!("Start of the work week!"),
         "Friday" => println!("Almost the weekend!"),
         "Saturday" | "Sunday" => println!("It's the weekend!"),
         _ => println!("Just another day."),
    }

    let sum = add(5, 10);
    println!("The sum is: {}", sum);

    if day == "Monday" {
        println!("It's Monday!");
    } else {
        println!("It's not Monday.");
    }

    if sum > 10 {
        println!("Sum is greater than 10");
    } else if sum == 10 {
        println!("Sum is exactly 10");
    } else {
        println!("Sum is less than 10");
    }
}


fn print_hello() -> () {
    println!("Hello, world!");
}

fn add(a: i32, b: i8) -> i32 {
    a + b as i32
}