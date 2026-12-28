use std::{thread::sleep, time::Duration};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let Some(text) = args.get(1).cloned() else {
        eprintln!("No text were received");
        return Ok(());
    };
    let chs: Vec<char> = text.chars().collect();
    let size: usize = chs.len();
    let mut animation: Vec<char> = vec![' '; size];
    print!("\x1b[2J");
    for i in 0..size {
        for j in 32..=chs[i] as u8 {
            animation[i] = j as char;
            print!("\x1b[H");
            let anim: String = animation.iter().collect();
            println!("{}", anim);
            sleep(Duration::from_millis(5));
        }
    }
    Ok(())
}
