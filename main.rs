// Snake Game in Rust
// Run: cargo run (or rustc main.rs && ./main)

use std::io::{self, Write};
use std::collections::VecDeque;
use rand::Rng;

const W: usize = 20;
const H: usize = 20;

fn main() {
    let mut snake: VecDeque<(usize, usize)> = VecDeque::new();
    snake.push_back((W / 2, H / 2));
    snake.push_back((W / 2, H / 2 - 1));
    snake.push_back((W / 2, H / 2 - 2));
    let mut dir: (isize, isize) = (0, 1);
    let mut score = 0;
    let mut rng = rand::thread_rng();
    let mut food = (rng.gen_range(0..W), rng.gen_range(0..H));

    loop {
        draw(&snake, &food, score);

        // Simple input: enter direction + Enter
        print!("  Direction (WASD/Q): ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let c = input.trim().chars().next().unwrap_or(' ');
        match c {
            'w' | 'W' => if dir.1 != 1 { dir = (0, -1) }
            's' | 'S' => if dir.1 != -1 { dir = (0, 1) }
            'a' | 'A' => if dir.0 != 1 { dir = (-1, 0) }
            'd' | 'D' => if dir.0 != -1 { dir = (1, 0) }
            'q' | 'Q' => break,
            _ => {}
        }

        let head = snake.front().unwrap();
        let nx = head.0 as isize + dir.0;
        let ny = head.1 as isize + dir.1;

        if nx < 0 || nx >= W as isize || ny < 0 || ny >= H as isize {
            println!("\n  Game Over! Hit wall. Final Score: {}", score);
            break;
        }
        let new_head = (nx as usize, ny as usize);
        if snake.contains(&new_head) {
            println!("\n  Game Over! Ate yourself. Final Score: {}", score);
            break;
        }

        snake.push_front(new_head);
        if new_head == food {
            score += 1;
            food = (rng.gen_range(0..W), rng.gen_range(0..H));
        } else {
            snake.pop_back();
        }
    }
}

fn draw(snake: &VecDeque<(usize, usize)>, food: &(usize, usize), score: i32) {
    print!("\x1B[2J\x1B[H");
    println!("\n  Score: {}\n  {:#<width$}", score, "", width = W + 2);
    for y in 0..H {
        print!("  #");
        for x in 0..W {
            if snake.front().unwrap() == &(x, y) { print!("O"); }
            else if snake.contains(&(x, y)) { print!("o"); }
            else if food == &(x, y) { print!("*"); }
            else { print!(" "); }
        }
        println!("#");
    }
    println!("  {:#<width$}", "", width = W + 2);
}
