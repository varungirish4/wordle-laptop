use macroquad::prelude::*; // everything we need for windows, drawing, colours and keyboard input
use wordle::{Feedback, Game, MAX_GUESSES, WORD_LENGTH, build_dictionary, pick_answer};

/// The whole word list, copied INTO the program when it is compiled (include_str!).
///
/// A web page cannot read files from the computer, so instead of opening
/// dictionary.txt while running, we pack its text inside the program itself.
/// The path is relative to this file: src/main.rs -> ../../dictionary.txt
const DICTIONARY_TEXT: &str = include_str!("../../dictionary.txt");

// ---------- sizes (in pixels) ----------

/// Width of the window.
const WINDOW_W: f32 = 500.0;
/// Height of the window.
const WINDOW_H: f32 = 720.0;
/// Width and height of one letter tile.
const TILE: f32 = 60.0;
/// Empty space between two tiles.
const GAP: f32 = 8.0;
/// Y position of the top of the grid.
const GRID_TOP: f32 = 70.0;
/// Y position of the message line (errors, win and lose text).
const MESSAGE_Y: f32 = 505.0;
/// Y position of the top of the on-screen keyboard.
const KEYBOARD_TOP: f32 = 530.0;
/// Width of one key of the on-screen keyboard.
const KEY_W: f32 = 38.0;
/// Height of one key of the on-screen keyboard.
const KEY_H: f32 = 46.0;
/// Empty space between two keys.
const KEY_GAP: f32 = 6.0;

// ---------- colours (red, green, blue, alpha; each from 0.0 to 1.0) ----------

/// Background of the window.
const BACKGROUND: Color = Color::new(0.07, 0.07, 0.08, 1.0);
/// Tile / key colour for a letter in the right place.
const GREEN: Color = Color::new(0.33, 0.55, 0.31, 1.0);
/// Tile / key colour for a letter in the wrong place.
const YELLOW: Color = Color::new(0.71, 0.62, 0.23, 1.0);
/// Tile / key colour for a letter that is not in the word.
const GRAY: Color = Color::new(0.23, 0.23, 0.25, 1.0);
/// Key colour for a letter that has not been guessed yet.
const KEY_UNUSED: Color = Color::new(0.51, 0.51, 0.53, 1.0);
/// Border colour of an empty tile.
const OUTLINE: Color = Color::new(0.32, 0.32, 0.34, 1.0);
/// Border colour of a tile the player has typed a letter into.
const OUTLINE_TYPED: Color = Color::new(0.55, 0.55, 0.57, 1.0);

/// The keys of the on-screen keyboard, one text per row.
const KEY_ROWS: [&str; 3] = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

/// Settings for the window, read by macroquad when the program starts.
fn window_conf() -> Conf {
    Conf {
        // the text in the title bar of the window
        window_title: "Wordle".to_string(),
        // macroquad wants whole numbers here, so we convert our f32 sizes
        window_width: WINDOW_W as i32,
        window_height: WINDOW_H as i32,
        // every other setting keeps its default value
        ..Default::default()
    }
}

/// Picks the colour for a letter from what the game knows about it.
/// `None` means "not guessed yet", which only happens for keyboard keys.
fn status_color(status: Option<Feedback>) -> Color {
    // one colour for each case
    match status {
        Some(Feedback::Correct) => GREEN,
        Some(Feedback::Present) => YELLOW,
        Some(Feedback::Absent) => GRAY,
        None => KEY_UNUSED,
    }
}

/// Draws some text so that its middle is at the point (`center_x`, `center_y`).
fn draw_centered_text(text: &str, center_x: f32, center_y: f32, font_size: f32, color: Color) {
    // asks macroquad how wide and tall this text will be
    let size = measure_text(text, None, font_size as u16, 1.0);
    // draw_text wants the left edge and the baseline, so we shift by half the width and height
    draw_text(
        text,
        center_x - size.width / 2.0,
        center_y + size.height / 2.0,
        font_size,
        color,
    );
}

/// Draws the 6 x 5 grid of tiles: the guesses made, the word being typed, and empty tiles.
fn draw_grid(game: &Game, typing: &str) {
    // how many guesses have been made so far
    let made = game.guesses().len();
    // goes through every row of the grid
    for row in 0..MAX_GUESSES {
        // goes through every tile of that row
        for col in 0..WORD_LENGTH {
            // the top-left corner of this tile
            let x = (WINDOW_W - grid_width()) / 2.0 + col as f32 * (TILE + GAP);
            let y = GRID_TOP + row as f32 * (TILE + GAP);

            // works out which letter (if any) and which fill colour (if any) this tile has
            let (letter, fill) = if row < made {
                // a finished guess: its letter, filled with the colour of its feedback
                let letter = game.guesses()[row].chars().nth(col);
                (letter, Some(status_color(Some(game.results()[row][col]))))
            } else if row == made {
                // the row being typed: the letters typed so far, with no fill colour
                (typing.chars().nth(col), None)
            } else {
                // a row for a later guess: empty
                (None, None)
            };

            // draws the tile: filled if it has a colour, otherwise just a border
            if let Some(color) = fill {
                draw_rectangle(x, y, TILE, TILE, color);
            } else if letter.is_some() {
                draw_rectangle_lines(x, y, TILE, TILE, 2.0, OUTLINE_TYPED);
            } else {
                draw_rectangle_lines(x, y, TILE, TILE, 2.0, OUTLINE);
            }

            // draws the letter in the middle of the tile
            if let Some(c) = letter {
                draw_centered_text(&c.to_string(), x + TILE / 2.0, y + TILE / 2.0, 36.0, WHITE);
            }
        }
    }
}

/// The total width of the grid, used to centre it in the window.
fn grid_width() -> f32 {
    WORD_LENGTH as f32 * TILE + (WORD_LENGTH - 1) as f32 * GAP
}

/// Draws the on-screen keyboard, coloured by what we know about each letter.
fn draw_keyboard(game: &Game) {
    // goes through the three rows of keys
    for (row, keys) in KEY_ROWS.iter().enumerate() {
        // the number of keys in this row
        let count = keys.len() as f32;
        // the total width of this row, used to centre it
        let row_width = count * KEY_W + (count - 1.0) * KEY_GAP;
        // the x position of the first key of this row
        let left = (WINDOW_W - row_width) / 2.0;
        // the y position of every key of this row
        let y = KEYBOARD_TOP + row as f32 * (KEY_H + KEY_GAP);
        // goes through every letter of the row
        for (i, letter) in keys.chars().enumerate() {
            // the x position of this key
            let x = left + i as f32 * (KEY_W + KEY_GAP);
            // draws the key, coloured by what the game knows about this letter
            draw_rectangle(x, y, KEY_W, KEY_H, status_color(game.letter_status(letter)));
            // draws the letter in the middle of the key
            draw_centered_text(&letter.to_string(), x + KEY_W / 2.0, y + KEY_H / 2.0, 24.0, WHITE);
        }
    }
}

/// Picks a random secret word, using macroquad's own random number generator.
fn random_word(words: &[String]) -> &str {
    // a random number from 0 up to (not including) the number of words
    let random_number = rand::gen_range(0, words.len());
    // the library turns that number into a word of the list
    pick_answer(words, random_number)
}

/// Runs the window: handle the keyboard, then draw, once for every frame (about 60 times a second).
#[macroquad::main(window_conf)]
async fn main() {
    // builds the trie and the list of answers from the packed-in word list
    let (trie, words) = build_dictionary(DICTIONARY_TEXT);
    // gives the random number generator a different starting point every run (the current time)
    rand::srand(miniquad::date::now() as u64);
    // starts a game with a random secret word
    let mut game = Game::new(random_word(&words));
    // the letters the player has typed for the current guess
    let mut typing = String::new();
    // a message to show under the grid (for example "That word is not in the word list.")
    let mut message = String::new();

    // this loop runs once per frame, until the window is closed
    loop {
        // ---------- 1. handle the keyboard ----------
        if game.is_over() {
            // when the game is over, Enter starts a new game
            if is_key_pressed(KeyCode::Enter) {
                // a new game with a new random word
                game = Game::new(random_word(&words));
                // forgets the old typing and message
                typing.clear();
                message.clear();
            }
        } else {
            // get_char_pressed gives the characters typed since the last frame, one at a time
            while let Some(c) = get_char_pressed() {
                // only accepts letters, and only while the word is not full yet
                if c.is_ascii_alphabetic() && typing.len() < WORD_LENGTH {
                    // adds the letter in upper case
                    typing.push(c.to_ascii_uppercase());
                    // typing something hides the old error message
                    message.clear();
                }
            }
            // Backspace removes the last typed letter
            if is_key_pressed(KeyCode::Backspace) {
                typing.pop();
                message.clear();
            }
            // Enter sends the typed word to the game
            if is_key_pressed(KeyCode::Enter) {
                match game.submit_guess(&typing, &trie) {
                    // the guess was accepted: the row is now filled, so start an empty one
                    Ok(()) => {
                        typing.clear();
                        message.clear();
                    }
                    // the guess was refused: show the reason and keep the letters typed
                    Err(e) => message = e.message().to_string(),
                }
            }
        }

        // ---------- 2. work out the message line ----------
        // when the game is over, the win / lose text replaces any error message
        let shown_message = if game.is_won() {
            format!("You got it in {}! Press Enter to play again.", game.guesses().len())
        } else if game.is_lost() {
            format!("The word was {}. Press Enter to play again.", game.answer())
        } else {
            message.clone()
        };

        // ---------- 3. draw everything ----------
        // paints the whole window with the background colour
        clear_background(BACKGROUND);
        // we always draw as if the screen was WINDOW_W x WINDOW_H pixels;
        // this camera stretches that picture to fit the real window (or the web page)
        set_camera(&Camera2D::from_display_rect(Rect::new(0.0, WINDOW_H, WINDOW_W, -WINDOW_H)));
        // the title at the top
        draw_centered_text("WORDLE", WINDOW_W / 2.0, 35.0, 44.0, WHITE);
        // the grid of tiles
        draw_grid(&game, &typing);
        // the message under the grid
        draw_centered_text(&shown_message, WINDOW_W / 2.0, MESSAGE_Y, 24.0, WHITE);
        // the on-screen keyboard
        draw_keyboard(&game);

        // shows the finished picture and waits for the next frame
        next_frame().await;
    }
}
