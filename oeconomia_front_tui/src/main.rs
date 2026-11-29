use std::process::exit;
use std::thread::sleep;
use std::time::Duration;
use std::io::{
    stdout,
    Result
};
use crossterm::{
    execute, 
    event,
    event::{
        poll,
        KeyCode,
        KeyEvent,
        KeyModifiers,
        Event
    },
    terminal
};

fn main() -> Result<()> {
    
    let mut stdout2 = stdout();
    execute!(stdout2,
        crossterm::terminal::SetTitle("Oeconomia!")
    )?;
    terminal::enable_raw_mode()?;
    simulate()?;
    Ok(())
}


fn simulate() -> Result<()> {
    println!("==Welcome===!");
    println!("Grow your kingdom and learn the very basics of economy!");
    println!("To quit, press C-c or C-q");
    loop {
        check_keys()?;
    }
}
fn check_keys() -> Result<()> {
    if poll(Duration::from_millis(500))? {
        match event::read()? {
            Event::Key(
                KeyEvent { 
                    code: KeyCode::Char('c'), 
                    modifiers: KeyModifiers::CONTROL, 
                    .. 
                }) => quit(),
            Event::Key(
                KeyEvent { 
                    code: KeyCode::Char('q'), 
                    modifiers: KeyModifiers::CONTROL, 
                    .. 
                }) => quit(),
            _ => ()
        }

    }
    Ok(())
}
fn quit() {
    println!("Quitting Oeconomia... Thanks for playing!");
    execute!(stdout(),
        terminal::disable_raw_mode()
    );
    sleep(Duration::from_millis(800));
    exit(0);
}