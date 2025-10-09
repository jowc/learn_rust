fn main() {
    let mut day: i8 = 27;

    loop {
        day -= 1;
        if day == 0 {
            break;
        } else if day == 2 {
            println!("is two day");
            // break;
        } else if day == 20 {
            println!("is twenty day");
            continue;
        } else {
            println!("day is {}", day);
        }

        println!("looping day {}", day);
    }

    day = 10;

    while day > 0 {
        day -= 1;
        println!("while day is {}", day);
    }
}
