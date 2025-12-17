use crossterm::event::{read, Event::Key, KeyCode::Char, KeyEvent, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};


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
        if let Err(e) =  self.repl(){
            panic!("{e:#?}");
        }
        print!("Goodbye. \r\n");
    }
    fn repl(&mut self) -> Result<(), std::io::Error> {
        enable_raw_mode()?;
        loop {
            /* if let keyword -> run read(). If it succeeds AND if the result is a Key event, then let me use it. Otherwise, ignore it
            This effectively filters out mouse resizing or other events automatically without needing the verbose match block. */
            if let Key(KeyEvent{
                code, modifiers, kind, state
            }) = read()? 
            {
                println!("Code: {code:?} Modifiers: {modifiers:?} Kind: {kind:?} State: {state:?} \r");
                
                match code {
                    Char('c') if modifiers == KeyModifiers::CONTROL => {
                        self.should_quit = true;
                   
                    }
                    _ => (),
                }
   
            }
            if self.should_quit {
                print!("\x1b[2J");
                break;
            }
        }
        // ? -> if it fails here return the error to the caller.
        disable_raw_mode()?;
        Ok(())
    }


}