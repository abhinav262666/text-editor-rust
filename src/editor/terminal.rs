use crossterm::cursor::MoveTo;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size, Clear, ClearType};
use crossterm::cursor::{Hide, Show};
use crossterm::style::{Print};
use std::io::{stdout, Error, Write};
use crossterm::{queue, Command};
use core::fmt::Display;

const NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");


pub struct Size {
    pub width: u16,
    pub height: u16,
}

pub struct Position {
    pub x_cord : u16,
    pub y_cord : u16,

}

pub struct Terminal;

pub struct View;

impl Terminal {
    pub fn terminate() -> Result<(), Error> {
        Self::execute()?;
        disable_raw_mode()?;
        Ok(())
    }

    pub fn initialize() -> Result<(), Error> {
        enable_raw_mode()?;
        Self::clear_screen()?;
        Self::clear_screen()?;
        Self::move_cursor_to(Position{x_cord:0, y_cord:0})?;
        Self::execute()?;
        Ok(())
    }

    pub fn clear_screen() -> Result<(), Error> {
        Self::queue_command(Clear(ClearType::All))?;
        Ok(())
    }

    pub fn size() -> Result<Size, Error> {
        let (width, height) = size()?;
        Ok(Size {width, height})
    }
    
    pub fn clear_line() -> Result<(), Error> {
        Self::queue_command(Clear(ClearType::CurrentLine))?;
        Ok(())
    }

    pub fn move_cursor_to(current_move : Position) -> Result<(), Error> {
        Self::queue_command(MoveTo(current_move.x_cord, current_move.y_cord))?;
        Ok(())
    }

    pub fn hide_cursor() ->  Result<(), Error> {
        Self::queue_command(Hide)?;
        Ok(())
    }

    pub fn show_cursor() -> Result<(),Error>{
        Self::queue_command(Show)?;
        Ok(())
    }
    pub fn print_stuff<T: Display>(string: T) -> Result<(), Error> {
        Self::queue_command(Print(string))?;
        Ok(())
    }

    pub fn execute() -> Result<(), Error> {
        stdout().flush()?;
        Ok(())
    }

    fn queue_command<T:Command>(command: T) -> Result<(), Error> {
        queue!(stdout(), command)?;
        Ok(())
    }
}


impl View {

    pub fn render() -> Result<(), Error>{
        let Size { height, .. } = Terminal::size()?;
        for current_row in 0..height {
            Terminal::clear_line()?;
            if current_row == height / 3 {
                Self::draw_welcome_message()?;
            } else {
                Self::draw_empty_row()?;
            }
            if current_row + 1 < height {
                Terminal::print_stuff("\r\n")?;
            }
        }
        Ok(())
    }

    fn draw_welcome_message() -> Result<(), Error> {
        let  mut welcome_message = format!("{NAME} editor -- version {VERSION}");
        let width: usize = Terminal::size()?.width as usize;
        let len: usize = welcome_message.len();
        let padding = (width - len) / 2;
        let spaces = " ".repeat(padding - 1);
        welcome_message = format!("~{spaces}{welcome_message}");
        welcome_message.truncate(width);
        Terminal::print_stuff(welcome_message)?;
        Ok(())
    }

    fn draw_empty_row() -> Result<(), Error> {
        Terminal::print_stuff("~")?;
        Ok(())
    }
}