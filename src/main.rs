mod ui;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::time::{Duration, Instant};

// Task structure
#[derive(Clone, Debug)]
pub struct Task {
    pub id: u32,
    pub name: String,
    pub deadline: String,
    pub completed: bool,
}

// Record entry
#[derive(Clone, Debug)]
pub struct Record {
    pub task_name: String,
    pub start_time: String,
    pub end_time: String,
    pub duration: String,
    pub description: String,
}

// App state
pub struct App {
    pub tasks: Vec<Task>,
    pub records: Vec<Record>,
    pub timer_running: bool,
    pub timer_minutes: u32,
    pub timer_seconds: u32,
    pub timer_total_seconds: u32,
    pub last_tick: Instant,
    pub should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            tasks: vec![
                Task {
                    id: 1,
                    name: "Refactor".to_string(),
                    deadline: "07:00".to_string(),
                    completed: false,
                },
                Task {
                    id: 2,
                    name: "Break".to_string(),
                    deadline: "11:15".to_string(),
                    completed: false,
                },
                Task {
                    id: 3,
                    name: "JIRA-55".to_string(),
                    deadline: "11:50".to_string(),
                    completed: false,
                },
                Task {
                    id: 4,
                    name: "JIRA-23".to_string(),
                    deadline: "12:10".to_string(),
                    completed: false,
                },
                Task {
                    id: 5,
                    name: "meeting".to_string(),
                    deadline: "13:45".to_string(),
                    completed: false,
                },
            ],
            records: vec![
                Record {
                    task_name: "Refactor".to_string(),
                    start_time: "07:00".to_string(),
                    end_time: "10:00".to_string(),
                    duration: "1h 00m".to_string(),
                    description: "Half-way done".to_string(),
                },
                Record {
                    task_name: "Break".to_string(),
                    start_time: "10:00".to_string(),
                    end_time: "11:15".to_string(),
                    duration: "1h 17m".to_string(),
                    description: "".to_string(),
                },
                Record {
                    task_name: "Refactor".to_string(),
                    start_time: "10:15".to_string(),
                    end_time: "11:15".to_string(),
                    duration: "1h 00m".to_string(),
                    description: "finishing".to_string(),
                },
                Record {
                    task_name: "Break".to_string(),
                    start_time: "11:15".to_string(),
                    end_time: "11:32".to_string(),
                    duration: "0h 17m".to_string(),
                    description: "".to_string(),
                },
                Record {
                    task_name: "JIRA-55".to_string(),
                    start_time: "11:50".to_string(),
                    end_time: "12:55".to_string(),
                    duration: "1h 25m".to_string(),
                    description: "about JIRA-25".to_string(),
                },
                Record {
                    task_name: "JIRA-23".to_string(),
                    start_time: "12:10".to_string(),
                    end_time: "13:10".to_string(),
                    duration: "0h 10m".to_string(),
                    description: "".to_string(),
                },
                Record {
                    task_name: "meeting".to_string(),
                    start_time: "13:45".to_string(),
                    end_time: "14:45".to_string(),
                    duration: "1h 00m".to_string(),
                    description: "".to_string(),
                },
                Record {
                    task_name: "JIRA-55".to_string(),
                    start_time: "14:45".to_string(),
                    end_time: "15:45".to_string(),
                    duration: "1h 00m".to_string(),
                    description: "".to_string(),
                },
                Record {
                    task_name: "Daily".to_string(),
                    start_time: "15:15".to_string(),
                    end_time: "17:00".to_string(),
                    duration: "0h 30m".to_string(),
                    description: "".to_string(),
                },
            ],
            timer_running: false,
            timer_minutes: 60,
            timer_seconds: 0,
            timer_total_seconds: 60 * 60,
            last_tick: Instant::now(),
            should_quit: false,
        }
    }

    fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('s') | KeyCode::Char(' ') => {
                self.toggle_timer();
            }
            KeyCode::Char('r') => {
                self.reset_timer();
            }
            _ => {}
        }
    }

    fn toggle_timer(&mut self) {
        self.timer_running = !self.timer_running;
        self.last_tick = Instant::now();
    }

    fn reset_timer(&mut self) {
        self.timer_running = false;
        self.timer_total_seconds = 60 * 60;
        self.timer_minutes = 60;
        self.timer_seconds = 0;
        self.last_tick = Instant::now();
    }

    fn update_timer(&mut self) {
        if self.timer_running {
            let now = Instant::now();
            let elapsed = now.duration_since(self.last_tick);

            if elapsed >= Duration::from_secs(1) {
                self.last_tick = now;

                if self.timer_total_seconds > 0 {
                    self.timer_total_seconds -= 1;
                    self.timer_minutes = self.timer_total_seconds / 60;
                    self.timer_seconds = self.timer_total_seconds % 60;
                } else {
                    self.timer_running = false;
                }
            }
        }
    }
}

fn main() -> Result<(), io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    loop {
        terminal.draw(|f| ui::render(f, &app))?;

        // Update timer
        app.update_timer();

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                app.handle_key(key.code);
            }
        }

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
