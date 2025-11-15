fn main() {
    struct Man {
        hair_color: String,
        height: i16,
        skin_tone: String
    }


    let man = Man {
        hair_color: String::from("black"),
        height: 182,
        skin_tone: String::from("brown")
    };

    println!("You are a man with this characteristics: {:?}", man.hair_color)
}
