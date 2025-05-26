use serde::{Deserialize, Serialize};
use rand::Rng;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub board: Vec<Vec<u32>>,
    pub score: u32,
    pub game_over: bool,
    pub won: bool,
}

impl GameState {
    pub fn new() -> Self {
        let mut game = GameState {
            board: vec![vec![0; 4]; 4],
            score: 0,
            game_over: false,
            won: false,
        };
        game.add_random_tile();
        game.add_random_tile();
        game
    }

    pub fn add_random_tile(&mut self) {
        let empty_cells: Vec<(usize, usize)> = (0..4)
            .flat_map(|i| (0..4).map(move |j| (i, j)))
            .filter(|&(i, j)| self.board[i][j] == 0)
            .collect();

        if !empty_cells.is_empty() {
            let mut rng = rand::thread_rng();
            let (i, j) = empty_cells[rng.gen_range(0..empty_cells.len())];
            self.board[i][j] = if rng.gen_bool(0.9) { 2 } else { 4 };
        }
    }

    pub fn move_left(&mut self) -> bool {
        let mut moved = false;
        for row in &mut self.board {
            let original = row.clone();
            Self::slide_and_merge(row);
            if original != *row {
                moved = true;
            }
        }
        moved
    }

    pub fn move_right(&mut self) -> bool {
        let mut moved = false;
        for row in &mut self.board {
            let original = row.clone();
            row.reverse();
            Self::slide_and_merge(row);
            row.reverse();
            if original != *row {
                moved = true;
            }
        }
        moved
    }

    pub fn move_up(&mut self) -> bool {
        let mut moved = false;
        for j in 0..4 {
            let mut column: Vec<u32> = (0..4).map(|i| self.board[i][j]).collect();
            let original = column.clone();
            Self::slide_and_merge(&mut column);
            for i in 0..4 {
                self.board[i][j] = column[i];
            }
            if original != column {
                moved = true;
            }
        }
        moved
    }

    pub fn move_down(&mut self) -> bool {
        let mut moved = false;
        for j in 0..4 {
            let mut column: Vec<u32> = (0..4).map(|i| self.board[i][j]).collect();
            let original = column.clone();
            column.reverse();
            Self::slide_and_merge(&mut column);
            column.reverse();
            for i in 0..4 {
                self.board[i][j] = column[i];
            }
            if original != column {
                moved = true;
            }
        }
        moved
    }

    fn slide_and_merge(line: &mut Vec<u32>) {
        // 移除零值
        let mut non_zero: Vec<u32> = line.iter().filter(|&&x| x != 0).cloned().collect();
        
        // 合并相邻相同的数字
        let mut merged = Vec::new();
        let mut i = 0;
        while i < non_zero.len() {
            if i + 1 < non_zero.len() && non_zero[i] == non_zero[i + 1] {
                merged.push(non_zero[i] * 2);
                i += 2;
            } else {
                merged.push(non_zero[i]);
                i += 1;
            }
        }

        // 填充零值
        merged.resize(4, 0);
        *line = merged;
    }

    pub fn is_game_over(&self) -> bool {
        // 检查是否有空格
        for row in &self.board {
            for &cell in row {
                if cell == 0 {
                    return false;
                }
            }
        }

        // 检查是否有可合并的相邻单元格
        for i in 0..4 {
            for j in 0..4 {
                let current = self.board[i][j];
                if (i > 0 && self.board[i - 1][j] == current)
                    || (i < 3 && self.board[i + 1][j] == current)
                    || (j > 0 && self.board[i][j - 1] == current)
                    || (j < 3 && self.board[i][j + 1] == current)
                {
                    return false;
                }
            }
        }

        true
    }

    pub fn has_won(&self) -> bool {
        self.board.iter().any(|row| row.iter().any(|&cell| cell >= 2048))
    }

    pub fn calculate_score(&mut self) {
        self.score = self.board
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&cell| cell > 0)
            .map(|&cell| cell * (cell as f64).log2() as u32)
            .sum();
    }

    pub fn make_move(&mut self, direction: &str) -> bool {
        let moved = match direction {
            "up" => self.move_up(),
            "down" => self.move_down(),
            "left" => self.move_left(),
            "right" => self.move_right(),
            _ => false,
        };

        if moved {
            self.calculate_score();
            self.add_random_tile();
            self.game_over = self.is_game_over();
            self.won = self.has_won();
        }

        moved
    }
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn new_game() -> GameState {
    GameState::new()
}

#[tauri::command]
fn make_move(mut game_state: GameState, direction: String) -> GameState {
    game_state.make_move(&direction);
    game_state
}

#[tauri::command]
fn get_best_move(game_state: GameState) -> String {
    // 简单的AI提示：随机选择一个有效移动
    let directions = ["up", "down", "left", "right"];
    for direction in &directions {
        let mut test_state = game_state.clone();
        if test_state.make_move(direction) {
            return direction.to_string();
        }
    }
    "up".to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, new_game, make_move, get_best_move])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
