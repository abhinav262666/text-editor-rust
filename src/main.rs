#![warn(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::arithmetic_side_effects, clippy::as_conversions, clippy::integer_division)]
mod editor;
use editor::Editor;
use editor::terminal::Terminal;

fn main() -> Result<(), std::io::Error> {
    
    let current_hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = Terminal::terminate();

        current_hook(panic_info);

    }));

    let args: Vec<String> = std::env::args().collect();

    let result = if let Some(file_name) = args.get(1) {
        Editor::default().run(Some(file_name))?;
    } else {
        Editor::default().run(None)?;
    };
    
    if let Err(err) = result {
        let _ = Terminal::terminate();
        println!("Errors {}", err);
    } 
}