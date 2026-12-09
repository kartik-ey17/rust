/*struct Agent {
    name: String,
    model: String,
    max_tokens: u32,
    is_running: bool,
}

impl Agent {
    fn new(name: String , model: String) -> Agent {
        Agent {
            name,
            model,
            max_tokens : 1_000_000,
            is_running : false,
        }
    }
    fn start(&mut self) {
        self.is_running = true;
    }
    fn stop(&mut self) {
        self.is_running = false;
    }
    fn restart(&mut self) {
        self.stop();
        self.start();
    }
    fn display_info(&self) {
        println!("Agent : {}" , self.name);
        println!("Model : {}" , self.model);
        println!("Max Tokens : {}" , self.max_tokens);
        println!("Status : {}" , self.is_running);
    }
}

fn main() {
    let mut agent = Agent::new(
        String::from("Z.ai"),
        String::from("GLM"),
    );
    agent.display_info();
    println!("*************************************");
    agent.restart();
    agent.display_info();
} */
/*struct Agent {
    name: String,
    max_tokens: u32,
}

fn main() {
    let agent1 = Agent {
        name: String::from("Researcher"),
        max_tokens: 100_000,
    };
    let agent2 = Agent {
        ..agent1
    };
    println!("{}" , agent2.name);
    println!("{}" , agent1.name);
}*/

/*use std::cmp::Ordering;
fn main() {
    let guess = 30;
    let secret_num: 32 = 50;

    match guess.cmp(&secret_num) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("Correct!"),
    }
} */

/*fn main() {
    let mut numbers: Vec<u32> = Vec::new();
    numbers.push(120);
    numbers.push(250);
    numbers.push(180);
    numbers.push(420);
    numbers.push(90);
    println!("{:?}" , numbers);
    println!("{}" , numbers.len());
    let removed = numbers.pop();
    println!("{:?}" , removed);
    println!("{:?}" , numbers);
    match numbers.get(2) {
        Some(value) => println!("{value}"),
        None => println!("Index does not exist.")
    }
}*/

/*fn main() {
    let numbers = vec![120 , 250 , 180 , 420 , 90];
    let mut total_resp_time = 0;
    let mut two_hundred_plus = 0;
    for number in &numbers {
        total_resp_time += number;
        if *number > 200 {
            two_hundred_plus += 1;
        }
    }
    println!("Total response time is {}" , total_resp_time);
    println!("Response times greater than 200ms are - {two_hundred_plus}");
    let avg = total_resp_time as f64/numbers.len() as f64;
    println!("Average response time is : {avg}");
}*/
/*fn main() {
    let mut numbers: Vec<u32> = Vec::with_capacity(10);
    println!("Length : {}" , numbers.len());
    println!("Capacity: {}" , numbers.capacity());
    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
    println!("Length : {}" , numbers.len());
    println!("Capacity: {}" , numbers.capacity());
    numbers.reserve(20);
    println!("Length : {}" , numbers.len());
    println!("Capacity: {}" , numbers.capacity());
} */

/*fn main() {
    let numbers = vec![12,25,36,41,58,63,72,89];
    let total: i32 = numbers.iter().sum();
    println!("{total}");
    let count = numbers.iter().count();
    println!("{count}");

    for number in numbers.iter(){
        println!("{number}");
    }
}*/

/*fn main() {
    let numbers = vec![120,250,180,420,90]; //ms
    let seconds: Vec<f64> = numbers
        .iter()
        .filter(|time| **time > 200)
        .map(|time| *time as f64/1000.0)
        .collect();
    
    let big_numbers: Vec<&u32> = numbers
        .iter()
        .filter(|time| **time > 200)
        .collect();
    
    let total: u32 = big_numbers.iter().map(|number| **number).sum();
    println!("{total}");
    println!("{:?}" , numbers);
    println!("{:?}" , seconds);
    println!("{:?}" , big_numbers);
}*/

/*fn main() {
    let jobs = vec![12,45,8,67,23,90,34];
    let exceed = jobs.iter().any(|&j| j > 80);
    let preceed = jobs.iter().all(|&j| j < 100);
    let first = jobs.iter().find(|&&j| j > 50);
    let flter: Vec<&u32> = jobs
        .iter()
        .filter(|j| **j > 30)
        .collect();

    let count = flter.iter().count();

    println!("{:?}" , flter);
    println!("{count}");
    println!("{exceed}");
    println!("{preceed}");
    println!("{:?}" , first);
    println!("{:?}" , jobs);
}*/

/*fn main() {
    let rows = 6;
    let columns = 10;

    let mut board = vec![vec!['.' ; columns]; rows];
    board[0][3] = '#';
    board[1][3] = '#';
    board[2][3] = '#';
    board[2][4] = '#';
    board[5][8] = '#';
    for row in &board {
        for cell in row {
            print!{"{cell}"};
        }
        println!();
    }
    println!("--------------------------------------");
    board[2][3] = '.';
    for row in &board {
        for cell in row {
            print!{"{cell}"};
        }
        println!();
    }
    let count = board
        .iter()
        .flatten()
        .filter(|&&hash| hash == '#')
        .count();
    
    println!("{count}");
}*/

/*fn main() {
    let board = vec![
        vec!['.','.','.'],
        vec!['.','#','.'],
        vec!['.','.','.'],
    ];

    let rows = board.len();
    let cols = board[0].len();

    println!("Rows: {rows}");
    println!("Columns: {cols}");

    match board.get(1).and_then(|row| row.get(1)) {
        Some(cell) => println!("{cell}"),
        None => println!("Invalid mofo."),
    }
    
    for row in &board {
        for cell in row {
            print!("{cell} ");
        }
        println!();
    }
}*/

/*fn set_cell(board: &mut Vec<Vec<char>>, row: usize, col: usize, value: char) {
    if let Some(cell) = board.get_mut(row).and_then(|r| r.get_mut(col)) {
        *cell = value;
    }
}

fn get_cell(board: &Vec<Vec<char>>, row: usize, col: usize) -> Option<&char> {
    board.get(row).and_then(|r| r.get(col))
}

fn clear_row(board: &mut Vec<Vec<char>>, row: usize) {
    if let Some(r) = board.get_mut(row) {
        r.fill('.');
    }
}

fn count_filled(board: &Vec<Vec<char>>) -> usize {
    board
        .iter()
        .flatten()
        .filter(|&&cell| cell == '#')
        .count()
}

fn main() {
    let mut board = vec![
        vec!['.','.','.'],
        vec!['.','#','.'],
        vec!['.','.','.'],
    ];
    let rows = board.len();
    let cols = board[0].len();
    set_cell(&mut board, 2 , 3 , 'l');
    clear_row(&mut board, 1);
    println!("{:?}" , board);
    println!("{}", count_filled(&board));
}*/