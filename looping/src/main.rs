use std::io;

fn main() -> io::Result<()> {
    let mut t = 0;
    let riddle = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    loop{
        println!("{}" , riddle);
        let mut a = String::new();
        io::stdin().read_line(&mut a)?;

        t += 1;

        if a.trim().eq_ignore_ascii_case("e")
            || a.trim().eq_ignore_ascii_case("the letter e") 
        {
            println!("you got it in {} tries" , t);
            break;
        }
    }
    Ok(())
}