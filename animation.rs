mod values;
use values::TIMER;
fn main() {
    let alph: Vec<char> = vec![
        '#', '@', '%', '&', '*', '+', '=', '~', '^', '?', '!', '$', '.', ',', ':', ';', '-', '_',
        '/', '|',
    ];
    let args: Vec<String> = std::env::args().collect();
    let Some(text) = args.get(1).cloned() else {
        eprintln!("Ничё не введено. Отмена");
        return;
    };
    let chs: Vec<char> = text.chars().collect();
    let size = text.chars().count();
    let mut animation: Vec<char> = vec![' '; size];
    print!("\x1b[2J");
    for i in 0..size {
        let mut alphc = alph.clone();
        alphc.push(chs[i]);
        for j in 0..alphc.len() {
            animation[i] = alphc[j];
            let animation_to_str: String = animation.iter().collect();
            print!("\x1b[H");
            println!("{}", animation_to_str);
            std::thread::sleep(std::time::Duration::from_millis(TIMER));
        }
    }
}
