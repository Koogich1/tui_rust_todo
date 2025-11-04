use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    style::Stylize,  
    text::Line,
    widgets::{Block, List, ListItem, ListState},
};
use ratatui::style::Style;

use crate::storage::load_note_filenames;

#[derive(Debug, Default)]
pub struct App {
	running: bool,
	notes: Vec<String>,
	selected_index: usize,
}

impl App {
	pub fn new() -> Self {
			let notes = load_note_filenames();
			Self {running: false, notes, selected_index: 0}
	}

	pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
			self.running = true;
			while self.running {
					terminal.draw(|frame| self.render(frame))?;
					self.handle_crossterm_events()?;
			}
			Ok(())
	}
	
	fn render(&self, frame: &mut Frame) {
			let title = Line::from("TODO TUI APP")
					.bold()
					.blue()
					.centered();

			let mut list_state = ListState::default();
			list_state.select(Some(self.selected_index));

			let items: Vec<ListItem> = self.notes
        .iter()
        .map(|note| ListItem::new(note.as_str()))
        .collect();
					
			let list = List::new(items)
        .block(Block::bordered().title(title))
        .highlight_style(Style::default().bold().yellow())
        .highlight_symbol("➤ ");
			
			frame.render_stateful_widget(list, frame.area(), &mut list_state);
	}

	fn handle_crossterm_events(&mut self) -> Result<()> {
			match event::read()? {
				Event::Key(key) if key.kind == KeyEventKind::Press => {
					self.on_key_event(key);
			}
					Event::Mouse(_) => {}
					Event::Resize(_, _) => {}
					_ => {}
			}
			Ok(())
	}

	fn on_key_event(&mut self, key: KeyEvent) {
		match key.code {
				KeyCode::Down => {
						if self.selected_index < self.notes.len().saturating_sub(1) {
								self.selected_index += 1;
						}
				}
				KeyCode::Up => {
						if self.selected_index > 0 {
								self.selected_index = self.selected_index.saturating_sub(1);
						}
				}
				KeyCode::Esc | KeyCode::Char('q') => self.quit(),
				_ => {}
		}
	}

	fn quit(&mut self) {
			self.running = false;
	}
}