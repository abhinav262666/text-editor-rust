use crossterm::event::{read, Event,  Event::Key, KeyCode::Char, KeyEvent, KeyModifiers};
mod terminal;
use terminal::{Terminal, Position, View};
use std::io::Error;






//Defintion block of the structm the struct is public so we can access it from elsewhere like main.rs
pub struct Editor {
    should_quit: bool,
}

//Implementation block of the struct
impl Editor {
    /*The implementation signature is tells use few things : it is public, it is a function, its' name is default (commomly used to create)
    whatever we, the implementors, consider a default version of the Editor struct */
    pub fn default() -> Self {   
        //The last line in a rust function if having ";" is not returned        
        Editor{should_quit: false}           
    }
    pub fn run (&mut self) {
        Terminal::initialize().unwrap();
        let result = self.repl();
        Terminal::terminate().unwrap();
        result.unwrap();
    }

 

    fn repl(&mut self) -> Result<(), Error> {
        loop {
            self.refresh_screen()?;
            if self.should_quit {
                 break;
            }
            let event = read()?;
            self.evaluate_event(&event);  
        }
        Ok(())
    }

    fn evaluate_event(&mut self, event : &Event){
        if let Key(KeyEvent{
            code, modifiers, ..
        }) = event
        {
            match code {
                Char('c') if *modifiers == KeyModifiers::CONTROL =>{
                    self.should_quit = true;
                }
                _ => (),
            }
        }
    }

    fn refresh_screen(&self) -> Result<(), Error>{
        Terminal::hide_cursor()?;
        if self.should_quit {
            Terminal::clear_screen()?;
            Terminal::print_stuff("Goodbye.\r\n")?;
        }
        else {
            View::render()?;
            Terminal::move_cursor_to(Position{x_cord:0, y_cord:0})?;
        }
        Terminal::show_cursor()?;
        Terminal::execute()?;
        Ok(())
    }
    



        





}