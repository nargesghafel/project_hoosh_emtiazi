use std::collections::LinkedList;
const MAZE_SIZE: usize = 7;
fn main() {
    loop {
        let maze = match read_maze() {
        Ok(maze) => maze,
        Err(error) => {
            println!("Invalid maze input: {:?}", error);
            continue;
    }
};
    let (start, end) = match find_start_end(&maze) {
    Ok((start, end)) => (start, end),
    Err(error) => {
    println!("Maze error: {:?}", error);

    if !ask_again() {
        break;
    }

    continue;
}
};
let parents = match bfs(&maze, &start, &end) {
    Some(parents) => parents,
    None => {
        println!("No path found!");

        if !ask_again() {
            break;
        }

        continue;
    }
};
    let path = match reconstruct_path(&parents, &start, &end) {
    Some(path) => path,
    None => {
        println!("Could not reconstruct the path!");
        continue;
    }
};
    let moves = match path_to_moves(&path) {
    Some(moves) => moves,
    None => {
        println!("Invalid path!");
        continue;
    }
};
    print_maze(&maze, &path);
    print_result(&path, moves.as_str());
    
        if !ask_again() {
            break;
        }
    }
}
struct Position {
    row: usize,
    col: usize,
}
struct Cell {
    position: Position,
    value: CellType,
}
struct Maze {
    cells: Vec<Vec<Cell>>,
}
enum CellType {
    Start,
    End,
    Wall,
    Empty,
}
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
#[derive(Debug)]
enum InputError {
    WrongLength,
    InvalidChar,
    WallCell,
    NotNumber,
    OutOfRange,
}

#[derive(Debug)]
enum MazeError {
    MissingStartOrEnd,
    DuplicateStartOrEnd,
}

fn read_line_trimmed() -> String {
    let mut input = String::new();

    std::io::stdin().read_line(&mut input).unwrap();

    return input.trim().to_string();
}

fn parse_maze_row(line: &str, row_index: usize) -> Result<Vec<Cell>, InputError> {
    if line.chars().count() != MAZE_SIZE {
        return Err(InputError::WrongLength);
    }

    let mut cells = Vec::new();

    for (col_index, ch) in line.chars().enumerate() {
        let value = match ch {
            'S' => CellType::Start,
            'E' => CellType::End,
            '#' => CellType::Wall,
            '.' => CellType::Empty,
            _ => return Err(InputError::InvalidChar),
        };

        let cell = Cell {
            position: Position {
                row: row_index,
                col: col_index,
            },
            value,
        };

        cells.push(cell);
    }

    Ok(cells)
}

fn read_maze() -> Result<Maze, InputError> {
    let mut cells: Vec<Vec<Cell>> = Vec::new();

    for row_index in 0..MAZE_SIZE {
        loop {
            println!("Enter row {}:", row_index + 1);

            let line = read_line_trimmed();

            match parse_maze_row(&line, row_index) {
                Ok(row) => {
                    cells.push(row);
                    break;
                }
                Err(error) => {
                    println!("Invalid input: {:?}", error);
                    println!("Please enter this row again.");
                }
            }
        }
    }

    Ok(Maze { cells })
}

fn find_start_end(maze: &Maze) -> Result<(Position, Position), MazeError> {
    let mut start: Option<Position> = None;
    let mut end: Option<Position> = None;

    for row in &maze.cells {
        for cell in row {
            match &cell.value {
                CellType::Start => {
                    if start.is_some() {
                        return Err(MazeError::DuplicateStartOrEnd);
                    }

                    start = Some(Position {
                        row: cell.position.row,
                        col: cell.position.col,
                    });
                }

                CellType::End => {
                    if end.is_some() {
                        return Err(MazeError::DuplicateStartOrEnd);
                    }

                    end = Some(Position {
                        row: cell.position.row,
                        col: cell.position.col,
                    });
                }

                _ => {}
            }
        }
    }

    if start.is_none() || end.is_none() {
        return Err(MazeError::MissingStartOrEnd);
    }

    Ok((start.unwrap(), end.unwrap()))
}

fn get_neighbors(maze: &Maze, position: &Position) -> Vec<Position> {
    let mut neighbors: Vec<Position> = Vec::new();

    if let Some(new_row) = position.row.checked_sub(1) {
        let new_col = position.col;

        if new_row < MAZE_SIZE && new_col < MAZE_SIZE {
            let cell = &maze.cells[new_row][new_col];

            if !matches!(&cell.value, CellType::Wall) {
                neighbors.push(Position {
                    row: new_row,
                    col: new_col,
                });
            }
        }
    }


    let new_row = position.row + 1;
    let new_col = position.col;

    if new_row < MAZE_SIZE && new_col < MAZE_SIZE {
        let cell = &maze.cells[new_row][new_col];

        if !matches!(&cell.value, CellType::Wall) {
            neighbors.push(Position {
                row: new_row,
                col: new_col,
            });
        }
    }


    if let Some(new_col) = position.col.checked_sub(1) {
        let new_row = position.row;

        if new_row < MAZE_SIZE && new_col < MAZE_SIZE {
            let cell = &maze.cells[new_row][new_col];

            if !matches!(&cell.value, CellType::Wall) {
                neighbors.push(Position {
                    row: new_row,
                    col: new_col,
                });
            }
        }
    }

    let new_row = position.row;
    let new_col = position.col + 1;

    if new_row < MAZE_SIZE && new_col < MAZE_SIZE {
        let cell = &maze.cells[new_row][new_col];

        if !matches!(&cell.value, CellType::Wall) {
            neighbors.push(Position {
                row: new_row,
                col: new_col,
            });
        }
    }

    neighbors
}
fn bfs(maze: &Maze,start: &Position,end: &Position,) -> Option<Vec<Vec<Option<(usize, usize)>>>> {
    let mut visited = vec![vec![false; MAZE_SIZE]; MAZE_SIZE];

    let mut parents = vec![vec![None; MAZE_SIZE]; MAZE_SIZE];

    let mut queue: LinkedList<(usize, usize)> = LinkedList::new();

    queue.push_back((start.row, start.col));

    visited[start.row][start.col] = true;

    while let Some((row, col)) = queue.pop_front() {
        if row == end.row && col == end.col {
            return Some(parents);
        }

        let current = Position { row, col };

        let neighbors = get_neighbors(maze, &current);

        for neighbor in neighbors {
            if !visited[neighbor.row][neighbor.col] {
                visited[neighbor.row][neighbor.col] = true;

                parents[neighbor.row][neighbor.col] = Some((row, col));

                queue.push_back((neighbor.row, neighbor.col));
            }
        }
    }

    None
}

fn reconstruct_path(parents: &Vec<Vec<Option<(usize, usize)>>>,start: &Position,end: &Position,) -> Option<Vec<Position>> {
    let mut path: Vec<Position> = Vec::new();

    let mut current = (end.row, end.col);

    path.push(Position {
        row: current.0,
        col: current.1,
    });

    while current != (start.row, start.col) {
        if let Some(parent) = parents[current.0][current.1] {
            current = parent;

            path.push(Position {
                row: current.0,
                col: current.1,
            });
        } else {
            return None;
        }
    }

    path.reverse();

    Some(path)
}


fn path_to_moves(path: &[Position]) -> Option<String> {
    let mut moves = String::new();

    for pair in path.windows(2) {
        let current = &pair[0];
        let next = &pair[1];

        if current.row == next.row && current.col + 1 == next.col {
            moves.push('R');
        } else if current.row == next.row && current.col == next.col + 1 {
            moves.push('L');
        } else if current.col == next.col && current.row + 1 == next.row {
            moves.push('D');
        } else if current.col == next.col && current.row == next.row + 1 {
            moves.push('U');
        } else {
            return None;
        }
    }

    Some(moves)
}

fn print_maze(maze: &Maze, path: &[Position]) {
    println!("\nMaze:");

    for row in &maze.cells {
        for cell in row {
            let is_path = path.iter().any(|position| {
                position.row == cell.position.row
                    && position.col == cell.position.col
            });

            let symbol = match cell.value {
                CellType::Start => 'S',
                CellType::End => 'E',
                CellType::Wall => '#',
                CellType::Empty => {
                    if is_path {
                        '*'
                    } else {
                        '.'
                    }
                }
            };

            print!("{} ", symbol);
        }

        println!();
    }

    println!("\nLegend:");
    println!("S = Start");
    println!("E = End");
    println!("# = Wall");
    println!(". = Empty");
    println!("* = Solved path");
}

fn print_result(path: &[Position], moves: &str) {
    println!("Maze solved!");
    println!("Path: {}", moves);
    println!("Number of moves: {}", moves.len());

    println!("Coordinates:");

    for position in path {
        println!("({}, {})", position.row, position.col);
    }
}
fn ask_again() -> bool {
    loop {
        println!("Do you want to solve another maze? (y/n)");

        let answer = read_line_trimmed();

        match answer.to_lowercase().as_str() {
            "y" => return true,
            "n" => return false,
            _ => println!("Invalid input! Please enter y or n."),
        }
    }
}
