use std::io;

fn main() {
    let a = "The letter e";
    let riddle = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    let mut t = 0;

    loop {
        let mut input = String::new();
        println!("{}", riddle);

        io::stdin().read_line(&mut input).expect("Failed to read line");
        t += 1;

        if input.trim() == a {
            println!("Number of trials: {}", t);
            break;
        }
    }
}