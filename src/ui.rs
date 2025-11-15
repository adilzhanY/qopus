use crate::App;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Row, Table},
};
use std::f32::consts::PI;

pub fn render(f: &mut Frame, app: &App) {
    // Main layout: Left panel (Records + Summary) and Right panel (Timer)
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .margin(1)
        .constraints([
            Constraint::Percentage(66), // Left: Records + Summary (2/3)
            Constraint::Percentage(34), // Right: Timer (1/3)
        ])
        .split(f.area());

    // Left panel split into Records (top) and Summary (bottom)
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(70), // Records
            Constraint::Percentage(30), // Summary
        ])
        .split(main_chunks[0]);

    render_records(f, left_chunks[0], app);
    render_summary(f, left_chunks[1], app);
    render_timer(f, main_chunks[1], app);
}

fn render_records(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" Work Records ");

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Create table rows
    let header = Row::new(vec!["Task Name", "Start", "End", "Duration", "Description"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .bottom_margin(1);

    let rows: Vec<Row> = app
        .records
        .iter()
        .map(|record| {
            Row::new(vec![
                record.task_name.clone(),
                record.start_time.clone(),
                record.end_time.clone(),
                record.duration.clone(),
                record.description.clone(),
            ])
            .style(Style::default().fg(Color::White))
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(20),
            Constraint::Percentage(12),
            Constraint::Percentage(12),
            Constraint::Percentage(15),
            Constraint::Percentage(41),
        ],
    )
    .header(header)
    .block(Block::default().border_type(BorderType::Rounded))
    .column_spacing(1);

    f.render_widget(table, inner);
}

fn render_summary(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Green))
        .title(" Summary ");

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Calculate summary data
    let task_totals = calculate_task_totals(app);

    let items: Vec<ListItem> = task_totals
        .iter()
        .map(|(task_name, total_time)| {
            let content = Line::from(vec![
                Span::styled(
                    format!("{:<20}", task_name),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:>10}", total_time),
                    Style::default().fg(Color::Yellow),
                ),
            ]);
            ListItem::new(content)
        })
        .collect();

    let list = List::new(items).block(Block::default().border_type(BorderType::Rounded));
    f.render_widget(list, inner);
}

fn calculate_task_totals(_app: &App) -> Vec<(String, String)> {
    // For demo purposes, returning sample data matching the image
    vec![
        ("JIRA-55".to_string(), "2h 25m".to_string()),
        ("Refactor".to_string(), "2h 00m".to_string()),
        ("meeting".to_string(), "1h 00m".to_string()),
        ("Break".to_string(), "1h 34m".to_string()),
        ("JIRA-23".to_string(), "0h 10m".to_string()),
        ("Daily".to_string(), "0h 30m".to_string()),
    ]
}

fn render_timer(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Magenta))
        .title(" Timer ");

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Split into sections: timer display, buttons, instructions
    let timer_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Percentage(60), // Timer display - bigger for circle
            Constraint::Length(10),     // Buttons
            Constraint::Min(2),         // Instructions
        ])
        .split(inner);

    // Timer display (simple rectangle)
    render_timer_display(f, timer_chunks[0], app);

    // Control buttons
    render_timer_controls(f, timer_chunks[1], app);

    // Instructions
    render_instructions(f, timer_chunks[2]);
}

fn render_timer_display(f: &mut Frame, area: Rect, app: &App) {
    // Progress from 0.0..1.0
    let total_seconds = 60.0 * 60.0; // 60 minutes
    let elapsed_seconds = total_seconds - app.timer_total_seconds as f64;
    let progress = (elapsed_seconds / total_seconds).clamp(0.0, 1.0);

    // Create braille-based circle with embedded figlet timer
    let circle_lines = create_braille_circle_with_timer(
        progress as f32,
        area.width as usize,
        area.height as usize,
        app.timer_minutes,
        app.timer_seconds,
    );

    let widget = Paragraph::new(circle_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Yellow)),
        );

    f.render_widget(widget, area);
}

fn create_braille_circle_with_timer(
    progress: f32,
    width: usize,
    height: usize,
    minutes: u32,
    seconds: u32,
) -> Vec<Line<'static>> {
    let width = width.saturating_sub(4).max(20); // Account for borders
    let height = height.saturating_sub(3).max(10);

    let pixel_w = width * 2;
    let pixel_h = height * 4;

    // Aspect ratio correction from user's algorithm
    let aspect_ratio = 0.88;

    let cx = pixel_w as f32 / 2.0;
    let cy = pixel_h as f32 / 2.0;

    // Radius - use 90% of the smaller dimension
    let radius = (pixel_h.min(pixel_w) as f32 * 0.45).min(cy * 0.9);

    // Pixel grids: 0=empty, 1=outline(gray), 2=filled(green)
    let mut pixels = vec![vec![0u8; pixel_h]; pixel_w];

    // Step 1: Draw full circle outline (all pixels set to 1 initially)
    // We'll change them to 2 (green) based on progress
    let total_steps = 720;
    for theta in 0..=total_steps {
        let a = theta as f32 * PI / 360.0;
        let x = cx + radius * a.cos() * aspect_ratio;
        let y = cy + radius * a.sin();
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        if ix >= 0 && iy >= 0 && ix < pixel_w as i32 && iy < pixel_h as i32 {
            pixels[ix as usize][iy as usize] = 1; // Initially all outline (gray)
        }
    }

    // Step 2: Change color of outline pixels to green based on progress
    // Start from top (12 o'clock) and go clockwise
    let filled_steps = (progress * total_steps as f32) as i32;
    for theta in 0..=filled_steps {
        let a = theta as f32 * PI / 360.0;
        // Start from top: subtract PI/2 to rotate from 3 o'clock to 12 o'clock
        let angle = a - PI / 2.0;
        let x = cx + radius * angle.cos() * aspect_ratio;
        let y = cy + radius * angle.sin();
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        if ix >= 0 && iy >= 0 && ix < pixel_w as i32 && iy < pixel_h as i32 {
            // Change existing outline pixel to filled (green)
            if pixels[ix as usize][iy as usize] == 1 {
                pixels[ix as usize][iy as usize] = 2;
            }
        }
    }

    // Generate figlet timer text
    let timer_text = format!("{}:{:02}", minutes, seconds);
    let figlet_lines = generate_figlet_text(&timer_text);

    // Compute figlet placement and clear underlying pixels so the text area is clean
    let figlet_height = figlet_lines.len();
    let figlet_width = figlet_lines.first().map(|s| s.chars().count()).unwrap_or(0);
    let center_row = height / 2;
    let figlet_start_row = center_row.saturating_sub(figlet_height / 2);
    let figlet_end_row = (figlet_start_row + figlet_height).min(height);
    let start_col = if width > figlet_width {
        (width - figlet_width) / 2
    } else {
        0
    };
    let end_col = (start_col + figlet_width).min(width);

    // Clear subpixels under the figlet area so the ASCII timer doesn't collide with braille dots
    for y_cell in figlet_start_row..figlet_end_row {
        for x_cell in start_col..end_col {
            // each cell maps to 2x4 subpixels
            for dx in 0..2 {
                for dy in 0..4 {
                    let px = x_cell * 2 + dx;
                    let py = y_cell * 4 + dy;
                    if px < pixel_w && py < pixel_h {
                        pixels[px][py] = 0;
                    }
                }
            }
        }
    }

    // Convert subpixels to Braille
    let mut lines = Vec::new();
    let center_row = height / 2;
    let figlet_height = figlet_lines.len();
    let figlet_start_row = center_row.saturating_sub(figlet_height / 2);

    for y_cell in 0..height {
        let mut spans = Vec::new();

        // Check if we're in the figlet text area
        let figlet_row_index = y_cell.saturating_sub(figlet_start_row);
        let in_figlet_area = y_cell >= figlet_start_row && figlet_row_index < figlet_height;

        for x_cell in 0..width {
            let mut code: u8 = 0;
            let mut max_value = 0u8; // Track the highest pixel value in this cell

            let dots = [
                (0, 0, 0),
                (0, 1, 1),
                (0, 2, 2),
                (1, 0, 3),
                (1, 1, 4),
                (1, 2, 5),
                (0, 3, 6),
                (1, 3, 7),
            ];

            for (dx, dy, bit) in dots {
                let px = x_cell * 2 + dx;
                let py = y_cell * 4 + dy;
                if let Some(val) = pixels.get(px).and_then(|col| col.get(py)).copied() {
                    if val > 0 {
                        code |= 1 << bit;
                        max_value = max_value.max(val); // Keep track of highest value (2 = filled > 1 = outline)
                    }
                }
            }

            let ch = char::from_u32(0x2800 + code as u32).unwrap_or(' ');
            let span = if max_value == 2 {
                // Filled pixels - show in bright GREEN using RGB
                Span::styled(ch.to_string(), Style::default().fg(Color::Rgb(0, 255, 0)))
            } else if max_value == 1 {
                // Outline pixels - show in dark gray using RGB
                Span::styled(
                    ch.to_string(),
                    Style::default().fg(Color::Rgb(128, 128, 128)),
                )
            } else {
                Span::raw(ch.to_string())
            };

            spans.push(span);
        }

        // Replace center portion with figlet text if in that area
        if in_figlet_area {
            let figlet_line = &figlet_lines[figlet_row_index];
            let figlet_width = figlet_line.chars().count();
            let start_col = if width > figlet_width {
                (width - figlet_width) / 2
            } else {
                0
            };

            // Build new spans with figlet text inserted
            let mut new_spans = Vec::new();
            for (i, span) in spans.iter().enumerate() {
                if i >= start_col && i < start_col + figlet_width {
                    let char_index = i - start_col;
                    if let Some(ch) = figlet_line.chars().nth(char_index) {
                        new_spans.push(Span::styled(
                            ch.to_string(),
                            Style::default()
                                .fg(Color::Cyan)
                                .add_modifier(Modifier::BOLD),
                        ));
                    } else {
                        new_spans.push(span.clone());
                    }
                } else {
                    new_spans.push(span.clone());
                }
            }
            lines.push(Line::from(new_spans));
        } else {
            lines.push(Line::from(spans));
        }
    }

    lines
}

fn generate_figlet_text(text: &str) -> Vec<String> {
    // Create a compact ASCII representation with FIXED WIDTH for all characters
    // Each number is exactly 5 characters wide, colon is 2 characters wide
    let chars: Vec<char> = text.chars().collect();

    // Simple 3-line ASCII art for numbers and colon
    let mut line1 = String::new();
    let mut line2 = String::new();
    let mut line3 = String::new();

    for ch in chars {
        match ch {
            '0' => {
                line1.push_str(" ▄▀▄ ");
                line2.push_str(" █ █ ");
                line3.push_str(" ▀▄▀ ");
            }
            '1' => {
                line1.push_str(" ▄█  "); // Fixed width: 5 chars
                line2.push_str("  █  ");
                line3.push_str(" ▄█▄ ");
            }
            '2' => {
                line1.push_str(" ▄▀▄ ");
                line2.push_str(" ▄▀  ");
                line3.push_str(" █▄▄ ");
            }
            '3' => {
                line1.push_str(" ▄▀▄ ");
                line2.push_str("  ▀▄ ");
                line3.push_str(" ▀▄▀ ");
            }
            '4' => {
                line1.push_str(" █ █ ");
                line2.push_str(" ▀▀█ ");
                line3.push_str("   █ ");
            }
            '5' => {
                line1.push_str(" █▀▀ ");
                line2.push_str(" ▀▀▄ ");
                line3.push_str(" ▄▄▀ ");
            }
            '6' => {
                line1.push_str(" ▄▀  "); // Fixed width: 5 chars
                line2.push_str(" █▀▄ ");
                line3.push_str(" ▀▄▀ ");
            }
            '7' => {
                line1.push_str(" ▀▀█ ");
                line2.push_str("   █ ");
                line3.push_str("   █ ");
            }
            '8' => {
                line1.push_str(" ▄▀▄ ");
                line2.push_str(" ▄▀▄ ");
                line3.push_str(" ▀▄▀ ");
            }
            '9' => {
                line1.push_str(" ▄▀▄ ");
                line2.push_str(" ▀▄█ ");
                line3.push_str("  ▄▀ ");
            }
            ':' => {
                line1.push_str(" ▄"); // Fixed width: 2 chars
                line2.push_str("  ");
                line3.push_str(" ▀");
            }
            _ => {
                line1.push_str("     "); // 5 spaces for unknown chars
                line2.push_str("     ");
                line3.push_str("     ");
            }
        }
    }

    vec![line1, line2, line3]
}
fn render_timer_controls(f: &mut Frame, area: Rect, app: &App) {
    let button_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(area);

    // Start/Stop button (toggles based on state)
    let start_stop_text = if app.timer_running {
        "STOP (S)"
    } else {
        "START (S)"
    };
    let start_stop_color = if app.timer_running {
        Color::Red
    } else {
        Color::Green
    };

    let start_stop_btn = Paragraph::new(start_stop_text)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(start_stop_color))
                .style(
                    Style::default()
                        .fg(start_stop_color)
                        .add_modifier(Modifier::BOLD),
                ),
        );
    f.render_widget(start_stop_btn, button_layout[0]);

    // Reset button
    let reset_btn = Paragraph::new("RESET (R)")
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow))
                .style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
        );
    f.render_widget(reset_btn, button_layout[1]);

    // Quit button
    let quit_btn = Paragraph::new("QUIT (Q)")
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
        );
    f.render_widget(quit_btn, button_layout[2]);
}

fn render_instructions(f: &mut Frame, area: Rect) {
    let instructions = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Controls:",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from("S/Space - Start/Stop"),
        Line::from("R - Reset timer"),
        Line::from("Q - Quit"),
    ];

    let widget = Paragraph::new(instructions)
        .alignment(Alignment::Left)
        .style(Style::default().fg(Color::DarkGray));

    f.render_widget(widget, area);
}
