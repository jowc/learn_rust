fn main() {
    let mut is_concert = true;
    let is_event = is_concert;

    is_concert = false;

    println!("{is_concert} is today {is_event}");

    let sushi = "Salmon";
    let dinner = sushi;

    println!("{sushi} food is {dinner}");

    let sushi_heap = String::from("Salmon");
    let mut dinner_heap = sushi_heap;

    dinner_heap = dinner_heap.replace("on", "an");

    // println!("{sushi_heap} food heap is {dinner_heap}");
    println!("Only one food heap is {dinner_heap}");

   let meal = eat_meal(dinner_heap);

   println!("The meal is {meal:?}")

}

fn eat_meal(mut meal: String) -> String{
    meal.clear();
    meal
}
