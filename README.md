# Tic Tac Toe in Rust

A simple **command-line Tic Tac Toe game** written in **Rust**.
This project was built while learning the Rust programming language and focuses on practicing core Rust concepts like vectors, borrowing, loops, pattern matching, and user input.

---

## Features

* Two-player terminal game (Player **X** vs Player **O**)
* Interactive command-line input
* Board updates after every move
* Automatic win detection
* Draw detection
* Input validation for occupied positions

---

## How the Game Works

The game uses a **3×3 board** represented by a Rust vector.

Board index layout:

```
0 | 1 | 2
---------
3 | 4 | 5
---------
6 | 7 | 8
```

Players take turns entering a position **1–9** corresponding to the board.

Example board during gameplay:

```
 X | O | X
-----------
   | X | O
-----------
 O |   | X
```

The game ends when:

* A player gets **3 in a row** (horizontal, vertical, or diagonal)
* The board fills up (**draw**)

---

## Rust Concepts Practiced

This project helped practice the following Rust fundamentals:

* Variables and mutability
* Functions
* Vectors (`Vec`)
* Borrowing (`&`)
* Pattern matching (`match`)
* `Option` type (`Some` / `None`)
* Loops
* Conditional statements
* User input with `stdin`

Example function for detecting a winner:

```rust
fn check_winner(board: &Vec<char>) -> Option<char>
```

It returns:

* `Some('X')` if player X wins
* `Some('O')` if player O wins
* `None` if there is no winner yet

---

## Running the Project

Make sure Rust is installed.

Check installation:

```
rustc --version
```

Clone the repository:

```
git clone https://github.com/yourusername/tic-tac-toe-rust.git
```

Navigate to the project directory:

```
cd tic-tac-toe-rust
```

Run the game:

```
cargo run
```

---

## Example Gameplay

```
   |   |  
-----------
   |   |  
-----------
   |   |  

Player X enter position (1-9):
5

   |   |  
-----------
   | X |  
-----------
   |   |  
```

---

## Future Improvements

Possible upgrades for the project:

* Add **AI opponent**
* Improve **input validation**
* Display **board numbers for empty cells**
* Add **restart game option**
* Create a **GUI version using egui or Bevy**
* Implement **Minimax algorithm for AI**

---

## Project Purpose

This project was built as a **Rust beginner exercise** to reinforce core language concepts and gain familiarity with Rust's ownership and type systems.

---
