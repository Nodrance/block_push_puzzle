use macroquad::prelude::*;
use ::rand::RngExt;
const COLORS: [Color; 7] = [
    RED, ORANGE, YELLOW, GREEN, BLUE, DARKBLUE, PURPLE
];

#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
#[repr(u8)]
enum Block {
    Red,
    Orange,
    Yellow,
    Green,
    LightBlue,
    DarkBlue,
    Purple,
}
impl Block {
    #[allow(dead_code)]
    fn from_index(index: u32) -> Option<Self> {
        match index {
            0 => Some(Block::Red),
            1 => Some(Block::Orange),
            2 => Some(Block::Yellow),
            3 => Some(Block::Green),
            4 => Some(Block::LightBlue),
            5 => Some(Block::DarkBlue),
            6 => Some(Block::Purple),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
enum BoardSide {
    Left,
    Right
}
impl std::ops::Not for BoardSide {
    type Output = Self;
    fn not(self) -> Self::Output {
        match self {
            BoardSide::Left => BoardSide::Right,
            BoardSide::Right => BoardSide::Left,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
enum BoardRow {
    Top,
    Middle,
    Bottom
}
impl BoardRow {
    fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(BoardRow::Top),
            1 => Some(BoardRow::Middle),
            2 => Some(BoardRow::Bottom),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Row(Block, Block);
impl Row {
    fn get(&self, side: BoardSide) -> Block {
        match side {
            BoardSide::Left => self.0,
            BoardSide::Right => self.1,
        }
    }
    fn set(&mut self, side: BoardSide, block: Block) {
        match side {
            BoardSide::Left => self.0 = block,
            BoardSide::Right => self.1 = block,
        }
    }
    fn push(&mut self, block: Block, side: BoardSide) -> Block {
        let pushed_out_block = self.get(!side);
        self.set(!side, self.get(side));
        self.set(side, block);
        pushed_out_block
    }
    fn iter(&self) -> impl Iterator<Item = &Block> {
        [&self.0, &self.1].into_iter()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Board{
    rows: [Row; 3],
    extra_block: Block,
    side: BoardSide,
}

impl std::default::Default for Board {
    fn default() -> Self {
        Self::new(
            [
                Row(Block::Red, Block::Orange),
                Row(Block::Yellow, Block::Green),
                Row(Block::LightBlue, Block::DarkBlue),
            ],
            Block::Purple,
            BoardSide::Left,
        )
    }
}

impl Board {
    fn new(rows: [Row; 3], extra_block: Block, side: BoardSide) -> Self {
        Self { rows, extra_block, side }
    }
    fn new_from_number(mut num: usize) -> Option<Self> {
        if num >= 10_080 {
            return None;
        }
        let side = if num >= 5_040 {
            num -= 5_040;
            BoardSide::Right
        } else {
            BoardSide::Left
        };
        let mut elems = vec![Block::Purple, Block::DarkBlue, Block::LightBlue, Block::Green, Block::Yellow, Block::Orange, Block::Red];
        let mut blocks = [Block::Red; 7];
        for i in (1..=7).rev() {
            let fact = (1..i).product::<usize>().max(1);
            let pos = num / fact;
            num %= fact;
            blocks[7 - i] = elems.remove(pos);
        }
        Some(Self::new(
            [
                Row(blocks[6], blocks[5]),
                Row(blocks[4], blocks[3]),
                Row(blocks[2], blocks[1]),
            ],
            blocks[0],
            side,
        ))
    }

    fn to_number(self) -> usize {
        let mut elems = vec![Block::Purple, Block::DarkBlue, Block::LightBlue, Block::Green, Block::Yellow, Block::Orange, Block::Red];
        let mut blocks = [Block::Red; 7];
        blocks[0] = self.extra_block;
        for (i, row) in self.rows.iter().enumerate() {
            blocks[6 - i*2] = row.0;
            blocks[5 - i*2] = row.1;
        }
        let mut index = 0;
        for (i, block) in blocks.iter().enumerate() {
            let pos = elems.iter().position(|&x| x == *block).unwrap();
            index += pos * (1..(7 - i)).product::<usize>().max(1);
            elems.remove(pos);
        }
        if self.side == BoardSide::Right {
            index += 5_040;
        }
        index
    }

    // fn is_solvable(&self) -> bool {
    //     let num = self.to_number();
    //     let row = [1,2].contains(&(num%4));
    //     let col_based_offest = (num/24).is_multiple_of(2);
    //     col_based_offest ^ row
    // }

    fn get(&self, row: BoardRow, side: BoardSide) -> Block {
        match row {
            BoardRow::Top => self.rows[0].get(side),
            BoardRow::Middle => self.rows[1].get(side),
            BoardRow::Bottom => self.rows[2].get(side),
        }
    }
    fn set(&mut self, row: BoardRow, side: BoardSide, block: Block) {
        match row {
            BoardRow::Top => self.rows[0].set(side, block),
            BoardRow::Middle => self.rows[1].set(side, block),
            BoardRow::Bottom => self.rows[2].set(side, block),
        }
    }
    fn push(&mut self, row: BoardRow) {
        self.extra_block = match row {
            BoardRow::Top => self.rows[0].push(self.extra_block, self.side),
            BoardRow::Middle => self.rows[1].push(self.extra_block, self.side),
            BoardRow::Bottom => self.rows[2].push(self.extra_block, self.side),
        };
        self.side = !self.side;
    }
    fn iter(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter()
    }
    fn solve(self, target: Board) -> Option<Vec<BoardRow>> {
        let mut queue = std::collections::VecDeque::new();
        let mut visited = std::collections::HashSet::new();
        queue.push_back((self, Vec::new()));
        visited.insert(self);
        while let Some((current_board, moves)) = queue.pop_front() {
            if current_board == target {
                return Some(moves);
            }
            // For each possible move, generate the next state and add to the queue if not visited
            for row in [BoardRow::Top, BoardRow::Middle, BoardRow::Bottom] {
                let mut next_board = current_board;
                next_board.push(row);
                if visited.insert(next_board) {
                    let mut next_moves = moves.clone();
                    next_moves.push(row);
                    queue.push_back((next_board, next_moves));
                }
            }
        }
        None
    }
}

struct SolutionRecord {
    row1_closer: bool,
    row2_closer: bool,
    row3_closer: bool,
    parity: bool,
    distance: usize,
}

#[allow(dead_code)]
impl SolutionRecord {
    fn to_byte(&self) -> u8 {
        (self.row1_closer as u8) << 7 |
        (self.row2_closer as u8) << 6 |
        (self.row3_closer as u8) << 5 |
        (self.parity as u8) << 4 |
        (self.distance.wrapping_sub(1) % 16) as u8
    }
    fn from_byte(byte: u8) -> Self {
        Self {
            row1_closer: (byte & 0b1000_0000) != 0,
            row2_closer: (byte & 0b0100_0000) != 0,
            row3_closer: (byte & 0b0010_0000) != 0,
            parity: (byte & 0b0001_0000) != 0,
            distance: ((byte & 0b0000_1111) as usize) + 1,
        }
    }
    fn update_row(byte: u8, row: usize, closer: bool) -> u8 {
        let mask = 1 << (7 - row);
        if closer {
            byte | mask
        } else {
            byte & !mask
        }
    }
    fn increase_distance(byte: u8) -> u8 {
        let distance = (byte & 0b0000_1111) + 1;
        (byte & 0b1111_0000) | (distance.min(15))
    }
}

#[macroquad::main("Block Game")]
async fn main() {
    let mut board: Board = Board::default();
    let mut mouse_row = BoardRow::Top;
    let mut rng = ::rand::rng();
    let mut input_number = -1;


    let mut seen_boards = std::collections::HashSet::new();
    for i in 0..10_080 {
        // Test that converting from number to board and back to number gives the same result, and that all numbers give a unique board
        let num = Board::new_from_number(i).unwrap().to_number();
        assert_eq!(i, num, "Board number mismatch: expected {}, got {}", i, num);
        assert!(seen_boards.insert(Board::new_from_number(i).unwrap()), "Duplicate board found for number {}", i);    
    }

    let mut solve_values = [0u8; 10_080];
    let mut queue = std::collections::VecDeque::new();
    let target = Board::new_from_number(0).unwrap();
    queue.push_back((target, 0));
    solve_values[target.to_number()] = SolutionRecord {
        row1_closer: false,
        row2_closer: false,
        row3_closer: false,
        parity: false,
        distance: 0,
    }.to_byte();
    // BFS to find the distance of each board from the target, and whether each move gets you closer or farther from the target, and store that in solve_values
    // We use solve_values as the visited set directly, if its uninitialized value of 0 means unvisited, and any nonzero value means visited, with the bits encoding the solution record
    // The highest possible distance is 16, so we store 1 less than the true distance in the 4 bits
    // The starting state also uses 15 despite being 0 away, but all the closer bits are false so it can be differentiated still
    while let Some((current_board, distance)) = queue.pop_front() {
        for row in [BoardRow::Top, BoardRow::Middle, BoardRow::Bottom] {
            let mut next_board = current_board;
            next_board.push(row);
            let next_num = next_board.to_number();
            if solve_values[next_num] == 0 {
                solve_values[next_num] = SolutionRecord {
                    row1_closer: row == BoardRow::Top,
                    row2_closer: row == BoardRow::Middle,
                    row3_closer: row == BoardRow::Bottom,
                    parity: false,
                    distance: distance + 1,
                }.to_byte();
                queue.push_back((next_board, distance + 1));
            } else if SolutionRecord::from_byte(solve_values[next_num]).distance == distance + 1 {
                let old_record = SolutionRecord::from_byte(solve_values[next_num]);
                solve_values[next_num] = SolutionRecord {
                    row1_closer: old_record.row1_closer || row == BoardRow::Top,
                    row2_closer: old_record.row2_closer || row == BoardRow::Middle,
                    row3_closer: old_record.row3_closer || row == BoardRow::Bottom,
                    parity: false,
                    distance: distance + 1,
                }.to_byte();
            }
        }
    }
    // do the same thing, but start from board 1 to get the odd parity boards
    let mut queue = std::collections::VecDeque::new();
    let target = Board::new_from_number(1).unwrap();
    queue.push_back((target, 0));
    solve_values[target.to_number()] = SolutionRecord {
        row1_closer: false,
        row2_closer: false,
        row3_closer: false,
        parity: true,
        distance: 0,
    }.to_byte();
    while let Some((current_board, distance)) = queue.pop_front() {
        for row in [BoardRow::Top, BoardRow::Middle, BoardRow::Bottom] {
            let mut next_board = current_board;
            next_board.push(row);
            let next_num = next_board.to_number();
            if solve_values[next_num] == 0 {
                solve_values[next_num] = SolutionRecord {
                    row1_closer: row == BoardRow::Top,
                    row2_closer: row == BoardRow::Middle,
                    row3_closer: row == BoardRow::Bottom,
                    parity: true,
                    distance: distance + 1,
                }.to_byte();
                queue.push_back((next_board, distance + 1));
            } else if SolutionRecord::from_byte(solve_values[next_num]).distance == distance + 1 {
                let old_record = SolutionRecord::from_byte(solve_values[next_num]);
                solve_values[next_num] = SolutionRecord {
                    row1_closer: old_record.row1_closer || row == BoardRow::Top,
                    row2_closer: old_record.row2_closer || row == BoardRow::Middle,
                    row3_closer: old_record.row3_closer || row == BoardRow::Bottom,
                    parity: true,
                    distance: distance + 1,
                }.to_byte();
            }
        }
    }
    
    let raw_hex_data = solve_values.iter().map(|byte| format!("{:02x}", byte)).collect::<Vec<String>>().join(" ");
    for chunk in raw_hex_data.as_bytes().chunks(150) {
        println!("{}", std::str::from_utf8(chunk).unwrap());
    }

    loop {
        // If the user clicks, slide the extra block in, pushing the blocks in the row to the other side and making the block on the other side the new extra block
        let mouse_pos = mouse_position();
        mouse_row = BoardRow::from_index((mouse_pos.1 / (screen_height() / 3.0)) as usize).unwrap_or(mouse_row);

        for key in [KeyCode::Key0, KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9].iter() {
            if is_key_pressed(*key) {
                if input_number == -1 {
                    input_number = 0;
                }
                input_number *= 10;
                input_number += match key {
                    KeyCode::Key0 => 0,
                    KeyCode::Key1 => 1,
                    KeyCode::Key2 => 2,
                    KeyCode::Key3 => 3,
                    KeyCode::Key4 => 4,
                    KeyCode::Key5 => 5,
                    KeyCode::Key6 => 6,
                    KeyCode::Key7 => 7,
                    KeyCode::Key8 => 8,
                    KeyCode::Key9 => 9,
                    _ => unreachable!()
                };
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            board.push(mouse_row);
        }
        // if the user presses the W key, load current number in input into the board, if the input number is -1 (the default value) then treat it as 0
        if is_key_pressed(KeyCode::W) {
            if input_number == -1 {
                input_number = 0;
            }
            board = Board::new_from_number(input_number as usize).unwrap_or_default();
            input_number = -1;
        }
        // if the user presses the S key, print the current board state as a number to the console and load it into the input number for editing
        if is_key_pressed(KeyCode::S) {
            let num = board.to_number();
            println!("Current board `number: {}", num);
            input_number = num as i32;
        }
        // If the user presses the X key, shuffle the board by randomly pushing blocks in from random sides and rows a random number of times between 100 and 200
        if is_key_pressed(KeyCode::X) {
            let num_pushes = rng.random_range(50..=100);
            for _ in 0..num_pushes*2 {
                let row = BoardRow::from_index(rng.random_range(0..=2)).unwrap();
                board.push(row);
            }
        }
        // If the user presses the Z key, solve the board by using a BFS to find the shortest sequence of pushes to get the board back to its initial state, 
        // then automatically perform those pushes, and print the number of moves in the solution and the sequence of moves to the console
        if is_key_pressed(KeyCode::Z) {
            if let Some(solution) = board.solve(Board::default()) {
                println!("Solution found in {} moves: {:?}", solution.len(), solution);
                for row in solution {
                    board.push(row);
                    next_frame().await;
                }
            } else {
                println!("No solution found for initial board state");
            }
        }
        // debug: if the user presses the Q key, swap the current row
        if is_key_pressed(KeyCode::Q) {
            let block = board.get(mouse_row, BoardSide::Left);
            let other_block = board.get(mouse_row, BoardSide::Right);
            board.set(mouse_row, BoardSide::Left, other_block);
            board.set(mouse_row, BoardSide::Right, block);
        }
        // A to shift the left column up
        if is_key_pressed(KeyCode::A) {
            let top_block = board.get(BoardRow::Top, BoardSide::Left);
            board.set(BoardRow::Top, BoardSide::Left, board.get(BoardRow::Middle, BoardSide::Left));
            board.set(BoardRow::Middle, BoardSide::Left, board.get(BoardRow::Bottom, BoardSide::Left));
            board.set(BoardRow::Bottom, BoardSide::Left, top_block);
        }


        // Draw blocks as 2 columns of 3 blocks each, with the extra block on the side of the board outside the boundaries
        let boundaries = Rect::new(screen_width()/3.0, 0.0, screen_width()/3.0, screen_height());
        let block_size = Vec2::new(boundaries.w / 2.0, boundaries.h / 3.0);
        for (i, row) in board.iter().enumerate() {
            for (j, block) in row.iter().enumerate() {
                let block_rect = Rect::new(boundaries.x + j as f32 * block_size.x, boundaries.y + i as f32 * block_size.y, block_size.x, block_size.y);
                draw_rectangle(block_rect.x, block_rect.y, block_rect.w, block_rect.h, COLORS[*block as usize]);
            }
        }
        let block_x = if board.side == BoardSide::Left {
            boundaries.x - block_size.x
        } else {
            boundaries.x + boundaries.w
        };
        let block_rect = Rect::new(block_x, boundaries.y + (mouse_row as usize) as f32 * block_size.y, block_size.x, block_size.y);
        draw_rectangle(block_rect.x, block_rect.y, block_rect.w, block_rect.h, COLORS[board.extra_block as usize]);

        // draw input number in the top center
        if input_number != -1 {
            let text = format!("Input: {}", input_number);
            let text_dimensions = measure_text(&text, None, 30, 1.0);
            draw_text(&text, screen_width() / 2.0 - text_dimensions.width / 2.0, 30.0, 30.0, WHITE);
        }

        // print controls in the bottom corner when shift is held
        if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
            let controls_text = "Controls:\nClick to push block\nNumbers to set input\nW to load input\nS to save input\nX to shuffle\nZ to solve\nQ to swap row\nA to shift left column up";
            for (i, line) in controls_text.lines().enumerate() {
                draw_text(line, 10.0, screen_height() - (controls_text.lines().count() - i) as f32 * 20.0, 20.0, WHITE);
            }
        }
        // draw solvable hashset as a grid of black and white squares
        // let grid_size = Vec2::new(screen_width() / 112.0, screen_height() / 90.0);
        // for index in 0..10_080 {
        //     let i = index % 112;
        //     let j = index / 112;
        //     let color = if (solvable_values.contains(&index) != Board::new_from_number(index).unwrap().is_solvable()) {
        //         WHITE
        //     } else {
        //         BLACK
        //     };
        //     draw_rectangle(i as f32 * grid_size.x, j as f32 * grid_size.y, grid_size.x, grid_size.y, color);
        // }
        next_frame().await;
    }
}