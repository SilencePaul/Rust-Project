use std::io;
use std::io::Write;

#[derive(Copy, Clone, PartialEq)]
enum Cell { Empty, Black, White }

type Board = [[Cell; 8]; 8];

fn convert_to_board(c: Cell) -> char {
    match c {
        Cell::Empty => '.',
        Cell::Black => 'B',
        Cell::White => 'W',
    }
}

// Print the board
fn print_board(board: &Board) {
    println!("  abcdefgh");
    let rows = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
    for (row_index, row) in board.iter().enumerate() {
        print!("{} ", rows[row_index]);
        for cell in row.iter() {
            print!("{}", convert_to_board(*cell));
        }
        println!();
    }
}

// Initialize the board with starting positions
fn initialize_board() -> Board {
    let mut board: Board = [[const { Cell::Empty }; 8]; 8];
    board[3][3] = Cell::White;
    board[3][4] = Cell::Black;
    board[4][3] = Cell::Black;
    board[4][4] = Cell::White;
    board
}

// Check the move is valid or not and return the positions to flip
fn check_valid_move(board: &Board, row: usize, col: usize, player: Cell) -> Vec<(usize, usize)> {
    if board[row][col] != Cell::Empty {
        return Vec::new();
    }
    
    let opponent = match player {
        Cell::Black => Cell::White,
        Cell::White => Cell::Black,
        Cell::Empty => return Vec::new(),
    };
    
    let mut pieces_to_flip = Vec::new();
    
    let directions = [(-1, -1), (-1, 0), (-1, 1), 
                    (0, -1), (0, 1), 
                    (1, -1), (1, 0), (1, 1)];
    
    // Find avalilable pieces to flip in all 8 directions
    for (dr, dc) in directions.iter() {
        let mut temp_flips = Vec::new();
        let mut r = row as i32 + dr;
        let mut c = col as i32 + dc;
        
        // Find opponent pieces in this direction
        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            let current_cell = board[r as usize][c as usize];
            
            if current_cell == opponent {
                temp_flips.push((r as usize, c as usize));
            } else if current_cell == player && !temp_flips.is_empty() {
                pieces_to_flip.extend(temp_flips);
                break;
            } else {
                break;
            }
            
            r += dr;
            c += dc;
        }
    }
    
    pieces_to_flip
}

// Check player has any valid moves
fn has_valid_moves(board: &Board, player: Cell) -> bool {
    for row in 0..8 {
        for col in 0..8 {
            if !check_valid_move(board, row, col, player).is_empty() {
                return true;
            }
        }
    }
    false
}

// Count pieces on the board and determine the winner
fn calculate_final_score(board: &Board) {
    let mut black_count = 0;
    let mut white_count = 0;
    
    for row in 0..8 {
        for col in 0..8 {
            match board[row][col] {
                Cell::Black => black_count += 1,
                Cell::White => white_count += 1,
                Cell::Empty => {}
            }
        }
    }
    
    if black_count > white_count {
        let difference = black_count - white_count;
        println!("Black wins by {} points!", difference);
    } else if white_count > black_count {
        let difference = white_count - black_count;
        println!("White wins by {} points!", difference);
    } else {
        println!("Draw!");
    }
}

fn main() {
    let mut board = initialize_board();
    let mut player_status = Cell::Black;
    let mut input = String::new();

    loop {
        print_board(&board);

        let current_player_char = match player_status {
            Cell::Black => 'B',
            Cell::White => 'W',
            Cell::Empty => panic!("Invalid player state"),
        };

        if !has_valid_moves(&board, player_status) {
            println!("{} player has no valid move.", current_player_char);

            player_status = match player_status {
                Cell::Black => Cell::White,
                Cell::White => Cell::Black,
                Cell::Empty => panic!("Invalid player state"),
            };

            if !has_valid_moves(&board, player_status) {
                let next_player_char = match player_status {
                    Cell::Black => 'B',
                    Cell::White => 'W',
                    Cell::Empty => panic!("Invalid player state"),
                };
                println!("{} player has no valid move.", next_player_char);
                calculate_final_score(&board);
                break;
            }

        }

        let player_char = match player_status {
            Cell::Black => 'B',
            Cell::White => 'W',
            Cell::Empty => panic!("Invalid player state"),
        };

        print!("Enter move for colour {} (RowCol): ", player_char);
        io::stdout().flush().expect("Failed to flush stdout.");

        input.clear();
        io::stdin().read_line(&mut input).expect("Failed to read line");

        if input.trim().is_empty() {
            println!("Invalid move. Try again.");
            continue;
        }
        else if input.trim().len() != 2 {
            println!("Invalid move. Try again.");
            continue;
        }
        
        let chars: Vec<char> = input.trim().to_lowercase().chars().collect();
        let row_char = chars[0];
        let col_char = chars[1];
        
        if !('a'..='h').contains(&row_char) {
            println!("Invalid move. Try again.");
            continue;
        }
        
        if !('a'..='h').contains(&col_char) {
            println!("Invalid move. Try again.");
            continue;
        }
        
        let row_index = (row_char as u8 - b'a') as usize;
        let col_index = (col_char as u8 - b'a') as usize;
        
        match board[row_index][col_index] {
            Cell::Empty => {
                let pieces_to_flip = check_valid_move(&board, row_index, col_index, player_status);
                
                if pieces_to_flip.is_empty() {
                    println!("Invalid move. Try again.");
                    continue;
                }
                
                board[row_index][col_index] = player_status;
                
                for (flip_row, flip_col) in pieces_to_flip {
                    board[flip_row][flip_col] = player_status;
                }

                player_status = match player_status {
                    Cell::Black => Cell::White,
                    Cell::White => Cell::Black,
                    Cell::Empty => panic!("Invalid player state"),
                };
            }
            Cell::Black | Cell::White => {
                println!("Invalid move. Try again.");
                continue;
            }
        }
        
    }

}
