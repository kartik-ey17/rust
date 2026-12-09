use std::collections::VecDeque;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self , Event , KeyCode},
    execute, queue,
    terminal::{
        self, Clear , ClearType, EnterAlternateScreen, LeaveAlternateScreen
    },
};
use rand::RngExt;

type Position = (usize , usize);

const ROWS: usize = 16;
const COLS: usize = 32;
const TICK_RATE: Duration = Duration::from_millis(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn is_opposite(self, other: Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GameStatus {
    Running,
    Paused,
    GameOver,
}

struct Snake {
    body: VecDeque<Position>,
    direction: Direction,
}

struct Game {
    snake: Snake,
    food: Option<Position>,
    score: u32,
    status: GameStatus,
}

impl Snake {
    fn new() -> Snake {
        let row = ROWS/2;
        let col = COLS/2;
        Snake {
            body: VecDeque::from([
                (row,col),
                (row,col-1),
                (row,col-2),
            ]),
            direction: Direction::Right,
        }
    }

    fn next_position(&self) -> Option<Position> {
        let &(row , col) = self.body.front()?;
        match self.direction {
            Direction::Up => Some((row.checked_sub(1)? , col)),
            Direction::Down => Some((row.checked_add(1)? , col)),
            Direction::Left => Some((row , col.checked_sub(1)?)),
            Direction::Right => Some((row , col.checked_add(1)?)),
        }
    }

    fn change_direction(&mut self , new_direction: Direction) {
        if !self.direction.is_opposite(new_direction) {
            self.direction = new_direction;
        }
    }
}

impl Game {
    fn new() -> Game {
        let snake = Snake::new();
        let mut game = Game {
            snake,
            food: None,
            score: 0,
            status: GameStatus::Running,
        };
        game.food = game.spawn_food();
        game
    }

    fn spawn_food(&self) -> Option<Position> {
        let mut available = Vec::new();
        for row in 0..ROWS {
            for col in 0..COLS {
                let position = (row,col);
                if !self.snake.body.contains(&position) {
                    available.push(position);
                }
            }
        }
        if available.is_empty() {
            return None;
        }
        let mut rng = rand::rng();
        let index = rng.random_range(0..available.len());
        Some(available[index])
    }

    fn tick(&mut self) {
        if !matches!(self.status , GameStatus::Running) {
            return;
        }
        let next = match self.snake.next_position() {
            Some(position) => position,
            None => {
                self.status = GameStatus::GameOver;
                return;
            }
        };
        let (row,col) = next;

        if row >= ROWS || col >= COLS {
            self.status = GameStatus::GameOver;
            return;
        }
        let eating = self.food == Some(next);

        let body_length = self.snake.body.len();
        let collision_length = if eating {
            body_length
        } else {
            body_length.saturating_sub(1)
        };

        let collision = self
            .snake
            .body
            .iter()
            .take(collision_length)
            .any(|position| *position == next);
        
        if collision {
            self.status = GameStatus::GameOver;
            return;
        }
        self.snake.body.push_front(next);
        if eating {
            self.score += 10;
            self.food = self.spawn_food();
            if self.food.is_none() {
                self.status = GameStatus::GameOver;
            }
        } else {
            self.snake.body.pop_back();
        }
    }

    fn toggle_pause(&mut self) {
        self.status = match self.status {
            GameStatus::Running => GameStatus::Paused,
            GameStatus::Paused => GameStatus::Running,
            GameStatus::GameOver => GameStatus::GameOver,
        };
    }

    fn restart(&mut self) {
        *self = Game::new();
    }

    fn render(&self) -> io::Result<()> {
        let stdout = io::stdout();
        let mut out = stdout.lock();

        queue!(
            out,
            MoveTo(0,0),
            Clear(ClearType::All)
        )?;

        write!(out, "+")?;
        for _ in 0..COLS {
            write!(out, "-")?;
        }
        write!(out , "+")?;

        for row in 0..ROWS {
            queue!(out, MoveTo(0, (row+1) as u16))?;
            write!(out, "|")?;
            for col in 0..COLS {
                let position = (row , col);
                let head = self.snake.body.front().copied();
                let symbol = if head == Some(position) {
                    '@'
                } else if self.snake.body.contains(&position) {
                    '#'
                } else if self.food == Some(position) {
                    '$'
                } else {
                    ' '
                };
                write!(out, "{symbol}")?;
            }
            write!(out, "|")?;
        }

        queue!(out, MoveTo(0, (ROWS + 1) as u16))?;
        write!(out, "+")?;
        for _ in 0..COLS {
            write!(out, "-")?;
        }
        write!(out, "+")?;

        queue!(out, MoveTo(0, (ROWS+2) as u16))?;
        write!(out , "Score: {}" , self.score)?;
        queue!(out, MoveTo(0, (ROWS+3) as u16))?;

        match self.status {
            GameStatus::Running => {
                write!(out , "Status: Running")?;
            }
            GameStatus::Paused => {
                write!(out, "Status: Paused")?;
            }
            GameStatus::GameOver => {
                write!(out, "GAME OVER! Final score: {}", self.score)?;
                queue!(out, MoveTo(0, (ROWS + 4) as u16))?;
                write!(out, "Press R to restart or Q to quit.")?;
            }
        }

        queue!(out, MoveTo(0, (ROWS+5) as u16))?;
        write!(
            out,
            "Controls: Arrow keys / WASD | P: Pause | Q: Quit"
        )?;
        out.flush()?;
        Ok(())
    }

    fn run(&mut self) -> io::Result<()> {
        self.render()?;
        let mut last_tick = Instant::now();
        let mut last_render = Instant::now();

        loop {
            if event::poll(Duration::from_millis(10))? {
                if let Event::Key(key_event) = event::read()? {
                    match key_event.code {
                        KeyCode::Char('q') => break,

                        KeyCode::Char('p') => {
                            self.toggle_pause();
                            last_tick = Instant::now();
                        }
                        KeyCode::Char('r') => {
                            if matches!(self.status , GameStatus::GameOver) {
                                self.restart();
                                last_tick = Instant::now();
                            }
                        }
                        KeyCode::Up | KeyCode::Char('w') => {
                            self.snake.change_direction(Direction::Up);
                        }
                        KeyCode::Down | KeyCode::Char('s') => {
                            self.snake.change_direction(Direction::Down);
                        }
                        KeyCode::Left | KeyCode::Char('a') => {
                            self.snake.change_direction(Direction::Left);
                        }
                        KeyCode::Right | KeyCode::Char('d') => {
                            self.snake.change_direction(Direction::Right);
                        }
                        _ => {}
                    }
                }
            }
            if matches!(self.status , GameStatus::Running) && last_tick.elapsed() >= TICK_RATE {
                self.tick();
                last_tick = Instant::now();
            }
            if last_render.elapsed() >= Duration::from_millis(50) {
                self.render()?;
                last_render = Instant::now();
            }
        }
        Ok(())
    }
}

struct TerminalGuard;
impl TerminalGuard {
    fn new() -> io::Result<TerminalGuard> {
        terminal::enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(error) = execute!(
            stdout,
            EnterAlternateScreen,
            Hide
        ) {
            let _ = terminal::disable_raw_mode();
            return Err(error);
        }
        Ok(TerminalGuard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = execute!(
            stdout,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

fn main() -> io::Result<()> {
    let terminal = TerminalGuard::new()?;
    let mut game = Game::new();
    game.run()
}