use std::io;

fn main() {
    let mut board = vec![' ';9];
    let mut current_player = 'X';

    loop{
        print_board(&board);

        println!("Player {} enter position (1-9): ", current_player);

        let pos = get_input();

        if board[pos] != ' ' {
            println!("Position already taken.");
            continue;
        }

        board[pos] = current_player;

        if let Some(winner) = check_winner(&board){
            print_board(&board);
            println!("Player {} wins!", winner);
            break;
        }

        if !board.contains(&' '){
            print_board(&board);
            println!("It's a draw!");
            break;
        }

        current_player = match current_player{
            'X' => 'O',
            'O' => 'X',
            _ => 'X'
        };
    }
}

fn print_board(board: &Vec<char>) {
    println!(" {} | {} | {}", board[0], board[1], board[2]);
    println!("-----------");
    println!(" {} | {} | {}", board[3], board[4], board[5]);
    println!("-----------");
    println!(" {} | {} | {}", board[6], board[7], board[8]);
}

fn get_input() -> usize{
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input.");

    let position:usize = input.trim().parse().expect("Enter a number");
    return position - 1;
}

fn check_winner(board: &Vec<char>) -> Option<char>{
    let wins = [
        [0,1,2],
        [3,4,5],
        [6,7,8],
        [0,3,6],
        [1,4,7],
        [2,5,8],
        [0,4,8],
        [2,4,6],
    ];

    for combo in wins{
        let [a, b, c] = combo;

        if board[a] != ' ' && board[a] == board[b] && board[b] == board[c]{
            return Some(board[a]);
        }
    }

    None
}