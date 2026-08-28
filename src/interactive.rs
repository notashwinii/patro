//! Interactive terminal browsing for the calendar command.

use std::io::{self, IsTerminal, Write};

use chrono::NaiveDate;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{
        self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::{
    calendar::{BsMonth, MonthView},
    presentation::BsDigits,
    render::{self, RenderOptions},
};

const MINIMUM_WIDTH: u16 = 45;
const MINIMUM_WIDE_WIDTH: u16 = 71;
const MINIMUM_HEIGHT: u16 = 18;

/// Configuration supplied by the command layer after all date parsing is complete.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Options {
    pub(crate) selected: BsMonth,
    pub(crate) home: BsMonth,
    pub(crate) today: NaiveDate,
    pub(crate) compact: bool,
    pub(crate) color_enabled: bool,
    pub(crate) digits: BsDigits,
}

/// Returns whether both streams required for raw keyboard interaction are terminals.
pub(crate) fn terminals_available() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// Runs the calendar browser until the user exits it.
pub(crate) fn run(options: Options) -> io::Result<()> {
    let mut session = TerminalSession::enter()?;
    let mut state = BrowserState::new(options);
    let mut viewport = Viewport::from(terminal::size()?);

    redraw(session.writer(), &state, viewport)?;

    loop {
        match event::read()? {
            Event::Key(key) => {
                let Some(action) = action_for_key(key) else {
                    continue;
                };

                if state.apply(action) {
                    break;
                }

                redraw(session.writer(), &state, viewport)?;
            }
            Event::Resize(columns, rows) => {
                viewport = Viewport::new(columns, rows);
                redraw(session.writer(), &state, viewport)?;
            }
            _ => {}
        }
    }

    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Viewport {
    columns: u16,
    rows: u16,
}

impl Viewport {
    const fn new(columns: u16, rows: u16) -> Self {
        Self { columns, rows }
    }
}

impl From<(u16, u16)> for Viewport {
    fn from((columns, rows): (u16, u16)) -> Self {
        Self::new(columns, rows)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Action {
    Previous,
    Next,
    Today,
    Quit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Notice {
    FirstSupportedMonth,
    LastSupportedMonth,
}

#[derive(Clone, Copy, Debug)]
struct BrowserState {
    selected: BsMonth,
    home: BsMonth,
    today: NaiveDate,
    compact: bool,
    color_enabled: bool,
    digits: BsDigits,
    notice: Option<Notice>,
}

impl BrowserState {
    const fn new(options: Options) -> Self {
        Self {
            selected: options.selected,
            home: options.home,
            today: options.today,
            compact: options.compact,
            color_enabled: options.color_enabled,
            digits: options.digits,
            notice: None,
        }
    }

    /// Applies an action and returns true only when the session should exit.
    fn apply(&mut self, action: Action) -> bool {
        match action {
            Action::Previous => match self.selected.previous() {
                Some(previous) => {
                    self.selected = previous;
                    self.notice = None;
                }
                None => self.notice = Some(Notice::FirstSupportedMonth),
            },
            Action::Next => match self.selected.next() {
                Some(next) => {
                    self.selected = next;
                    self.notice = None;
                }
                None => self.notice = Some(Notice::LastSupportedMonth),
            },
            Action::Today => {
                self.selected = self.home;
                self.notice = None;
            }
            Action::Quit => return true,
        }

        false
    }
}

struct TerminalSession {
    stdout: io::Stdout,
}

impl TerminalSession {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let mut stdout = io::stdout();

        if let Err(error) = execute!(stdout, EnterAlternateScreen, Hide, DisableLineWrap) {
            let _ = execute!(stdout, Show, EnableLineWrap, LeaveAlternateScreen);
            let _ = terminal::disable_raw_mode();
            return Err(error);
        }

        Ok(Self { stdout })
    }

    fn writer(&mut self) -> &mut io::Stdout {
        &mut self.stdout
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = execute!(self.stdout, Show, EnableLineWrap, LeaveAlternateScreen);
        let _ = self.stdout.flush();
        let _ = terminal::disable_raw_mode();
    }
}

fn redraw(stdout: &mut impl Write, state: &BrowserState, viewport: Viewport) -> io::Result<()> {
    queue!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;

    for (row, line) in frame_lines(state, viewport)?.iter().enumerate() {
        let row = u16::try_from(row).expect("interactive frame has a bounded height");
        queue!(
            stdout,
            MoveTo(0, row),
            Clear(ClearType::CurrentLine),
            Print(line)
        )?;
    }

    stdout.flush()
}

fn frame_lines(state: &BrowserState, viewport: Viewport) -> io::Result<Vec<String>> {
    let width = usize::from(viewport.columns);

    if viewport.columns < MINIMUM_WIDTH {
        return Ok(vec![fit_to_width(
            &format!(
                "Patro needs at least {MINIMUM_WIDTH} columns (now {}). Resize or press q to quit.",
                viewport.columns
            ),
            width,
        )]);
    }

    if viewport.rows < MINIMUM_HEIGHT {
        return Ok(vec![fit_to_width(
            &format!(
                "Patro needs at least {MINIMUM_HEIGHT} rows (now {}). Resize or press q to quit.",
                viewport.rows
            ),
            width,
        )]);
    }

    let view = MonthView::new(state.selected.year(), state.selected.month(), state.today)
        .map_err(|error| io::Error::other(format!("unable to render calendar: {error}")))?;
    let compact = state.compact || viewport.columns < MINIMUM_WIDE_WIDTH;
    let rendered = render::month(
        &view,
        RenderOptions::for_calendar(compact, state.color_enabled, state.digits, width),
    );
    let mut lines = rendered.lines().map(str::to_owned).collect::<Vec<_>>();
    lines.push(fit_to_width(footer(state), width));

    Ok(lines)
}

fn footer(state: &BrowserState) -> &'static str {
    match state.notice {
        Some(Notice::FirstSupportedMonth) => "Already at the first supported month · q quit",
        Some(Notice::LastSupportedMonth) => "Already at the last supported month · q quit",
        None => "←/h prev  →/l next  t today  q quit",
    }
}

fn fit_to_width(value: &str, width: usize) -> String {
    if UnicodeWidthStr::width(value) <= width {
        return value.to_owned();
    }

    let ellipsis = "…";
    let ellipsis_width = UnicodeWidthStr::width(ellipsis);
    let available_width = width.saturating_sub(ellipsis_width);
    let mut rendered = String::new();
    let mut used_width = 0;

    for character in value.chars() {
        let character_width = UnicodeWidthChar::width(character).unwrap_or(0);
        if used_width + character_width > available_width {
            break;
        }
        rendered.push(character);
        used_width += character_width;
    }

    if width >= ellipsis_width {
        rendered.push_str(ellipsis);
    }

    rendered
}

fn action_for_key(key: KeyEvent) -> Option<Action> {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return None;
    }

    match key.code {
        KeyCode::Left | KeyCode::Char('h' | 'H') => Some(Action::Previous),
        KeyCode::Right | KeyCode::Char('l' | 'L') => Some(Action::Next),
        KeyCode::Char('t' | 'T') => Some(Action::Today),
        KeyCode::Esc | KeyCode::Char('q' | 'Q') => Some(Action::Quit),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Action::Quit),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use unicode_width::UnicodeWidthStr;

    use super::{Action, BrowserState, Notice, Options, Viewport, action_for_key, frame_lines};
    use crate::{
        calendar::{BsMonth, FIRST_BS_YEAR, LAST_BS_YEAR},
        presentation::BsDigits,
    };

    #[test]
    fn maps_navigation_and_exit_keys() {
        assert_eq!(
            action_for_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
            Some(Action::Previous)
        );
        assert_eq!(
            action_for_key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::NONE)),
            Some(Action::Next)
        );
        assert_eq!(
            action_for_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Some(Action::Today)
        );
        assert_eq!(
            action_for_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Some(Action::Quit)
        );
        assert_eq!(
            action_for_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some(Action::Quit)
        );
    }

    #[test]
    fn browser_moves_and_returns_to_its_today_month() {
        let mut state = state(2083, 5, 2083, 5);

        assert!(!state.apply(Action::Next));
        assert_eq!(state.selected, month(2083, 6));
        assert!(!state.apply(Action::Previous));
        assert_eq!(state.selected, month(2083, 5));

        assert!(!state.apply(Action::Previous));
        assert_eq!(state.selected, month(2083, 4));
        assert!(!state.apply(Action::Today));
        assert_eq!(state.selected, month(2083, 5));
        assert!(state.apply(Action::Quit));
    }

    #[test]
    fn browser_stays_in_range_and_explains_boundary_navigation() {
        let mut first = state(FIRST_BS_YEAR, 1, FIRST_BS_YEAR, 1);
        let mut last = state(LAST_BS_YEAR, 12, LAST_BS_YEAR, 12);

        assert!(!first.apply(Action::Previous));
        assert_eq!(first.selected, month(FIRST_BS_YEAR, 1));
        assert_eq!(first.notice, Some(Notice::FirstSupportedMonth));

        assert!(!last.apply(Action::Next));
        assert_eq!(last.selected, month(LAST_BS_YEAR, 12));
        assert_eq!(last.notice, Some(Notice::LastSupportedMonth));
    }

    #[test]
    fn frames_fit_at_each_supported_interactive_width() {
        let state = state(2083, 5, 2083, 5);

        for width in [45, 49, 50, 56, 57, 63, 64, 70, 71, 80] {
            let lines = frame_lines(&state, Viewport::new(width, 24))
                .expect("frame should render at a supported width");
            assert!(
                lines
                    .iter()
                    .all(|line| UnicodeWidthStr::width(line.as_str()) <= usize::from(width)),
                "width {width}, frame lines: {lines:?}"
            );
            assert!(lines.last().is_some_and(|line| line.contains("q quit")));
        }
    }

    #[test]
    fn narrow_or_short_viewports_keep_listening_with_a_fitted_message() {
        let state = state(2083, 5, 2083, 5);
        let narrow = frame_lines(&state, Viewport::new(44, 24)).expect("frame should render");
        let short = frame_lines(&state, Viewport::new(80, 17)).expect("frame should render");

        assert!(narrow[0].contains("at least 45 columns"));
        assert!(short[0].contains("at least 18 rows"));
        assert!(UnicodeWidthStr::width(narrow[0].as_str()) <= 44);
        assert!(UnicodeWidthStr::width(short[0].as_str()) <= 80);
    }

    fn state(
        selected_year: i32,
        selected_month: u8,
        home_year: i32,
        home_month: u8,
    ) -> BrowserState {
        BrowserState::new(Options {
            selected: month(selected_year, selected_month),
            home: month(home_year, home_month),
            today: NaiveDate::from_ymd_opt(2026, 8, 28).expect("date is valid"),
            compact: false,
            color_enabled: false,
            digits: BsDigits::Devanagari,
        })
    }

    fn month(year: i32, month: u8) -> BsMonth {
        BsMonth::new(year, month).expect("month is valid")
    }
}
