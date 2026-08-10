#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Conway's game of life
//! 1. Any live cell with fewer than two live neighbours dies, as if by underpopulation.
//! 2. Any live cell with two or three live neighbours lives on to the next generation.
//! 3. Any live cell with more than three live neighbours dies, as if by overpopulation.
//! 4. Any dead cell with exactly three live neighbours becomes a live cell, as if by reproduction.

use ::rand::Rng;
use macroquad::prelude::*;
use std::fmt;

const BOARD_WIDTH: usize = 250;
const CELL_SIZE: f32 = 5.0;

#[derive(Debug, Eq, PartialEq)]
struct Cell {
    alive: bool,
}

impl Cell {
    fn is_alive(&self) -> bool {
        return self.alive != false;
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Life {
    width: usize,
    board: Vec<Cell>,
}

impl Life {
    fn new(width: usize) -> Self {
        let board_size = width.pow(2);
        let mut board = Vec::with_capacity(board_size);
        let mut rng = ::rand::rng();

        for _ in 0..board_size {
            let cell = Cell {
                alive: rng.random_bool(0.10),
            };
            board.push(cell)
        }

        Self { width, board }
    }

    fn get_neighbours(&self, index: usize) -> Vec<usize> {
        let mut neighbours: Vec<usize> = Vec::new();
        let row = (index / self.width) as isize;
        let col = (index % self.width) as isize;

        for d_row in -1..=1 {
            for d_col in -1..=1 {
                if d_row == 0 && d_col == 0 {
                    continue;
                }
                if (row + d_row < 0) || (row + d_row >= self.width as isize) {
                    continue;
                }
                if (col + d_col < 0) || (col + d_col >= self.width as isize) {
                    continue;
                }

                let candidate = (row + d_row) * (self.width as isize) + (col + d_col);
                neighbours.push(candidate as usize);
            }
        }
        neighbours
    }

    fn count_alive_neighbours(&self, index: usize) -> usize {
        let neighbours = self.get_neighbours(index);

        neighbours
            .iter()
            .filter(|&&i| self.board[i].is_alive())
            .count()
    }

    fn next_generation(&mut self) {
        let new_board: Vec<Cell> = (0..self.board.len())
            .map(|index| {
                if self.board[index].is_alive() {
                    match self.count_alive_neighbours(index) {
                        2..=3 => Cell { alive: true },
                        _ => Cell { alive: false },
                    }
                } else {
                    match self.count_alive_neighbours(index) {
                        3 => Cell { alive: true },
                        _ => Cell { alive: false },
                    }
                }
            })
            .collect();

        self.board = new_board;
    }
}

impl fmt::Display for Life {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (count, cell) in self.board.iter().enumerate() {
            if (count % self.width == 0) && (count != 0) {
                write!(f, "\n")?;
            }

            if cell.is_alive() {
                write!(f, "O")?;
            } else {
                write!(f, "-")?;
            }
        }
        Ok(())
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Game of Life".to_owned(),
        window_width: (BOARD_WIDTH as f32 * CELL_SIZE) as i32,
        window_height: (BOARD_WIDTH as f32 * CELL_SIZE) as i32,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut life = Life::new(BOARD_WIDTH);
    let mut frame_count = 0;
    let frames_per_generation = 5;
    let mut initial_delay_frames = 120;

    loop {
        clear_background(BLACK);

        for (index, cell) in life.board.iter().enumerate() {
            let row = index / life.width;
            let col = index % life.width;
            let color = if cell.is_alive() { WHITE } else { BLACK };

            draw_rectangle(
                col as f32 * CELL_SIZE,
                row as f32 * CELL_SIZE,
                CELL_SIZE - 2.0,
                CELL_SIZE - 2.0,
                color,
            );
        }

        frame_count += 1;
        if frame_count > initial_delay_frames
            && (frame_count - initial_delay_frames) % frames_per_generation == 0
        {
            initial_delay_frames = 0;
            life.next_generation();
            frame_count = 0;
        }

        next_frame().await;
    }
}
