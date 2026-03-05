use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style, Stylize},
    widgets::Paragraph,
    DefaultTerminal, Frame,
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?; 
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    
    let mut selected_menu = 0; 

    loop {
        
        terminal.draw(|frame| render(frame, selected_menu))?;

        
        if let Event::Key(key) = event::read()? {
            
            if key.kind == KeyEventKind::Press {
                match key.code {
                    
                    KeyCode::Up | KeyCode::Down => {
                        if selected_menu == 0 {
                            selected_menu = 1;
                        } else {
                            selected_menu = 0;
                        }
                    }
                    // กด Enter เพื่อตกลง
                    KeyCode::Enter => {
                        if selected_menu == 0 {
                            
                            
                            break Ok(()); 
                        } else if selected_menu == 1 {
                            
                            break Ok(());
                        }
                    }
                    // กด q หรือ Esc เพื่อบังคับออก
                    KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
                    _ => {} 
                }
            }
        }
    }
}


fn render(frame: &mut Frame, selected_menu: u8) {
    
    let chunks = Layout::vertical([
        Constraint::Length(3), 
        Constraint::Length(2), 
        Constraint::Length(1), 
        Constraint::Length(1), 
        Constraint::Min(0),    
    ])
    .split(frame.area());

    
    let title = Paragraph::new("=== PROJECT SHOOTER GAME ===")
        .alignment(Alignment::Center)
        .bold()
        .magenta(); 
    frame.render_widget(title, chunks[0]);

    
    
    let start_text = if selected_menu == 0 { "> START <" } else { "  START  " };
    let start_button = Paragraph::new(start_text)
        .alignment(Alignment::Center)
        .style(if selected_menu == 0 {
            Style::new().yellow().bold()
        } else {
            Style::new().white()
        });
    frame.render_widget(start_button, chunks[2]);

  
    let exit_text = if selected_menu == 1 { "> EXIT <" } else { "  EXIT  " };
    let exit_button = Paragraph::new(exit_text)
        .alignment(Alignment::Center)
        .style(if selected_menu == 1 {
            Style::new().red().bold()
        } else {
            Style::new().white()
        });
    frame.render_widget(exit_button, chunks[3]);
}

