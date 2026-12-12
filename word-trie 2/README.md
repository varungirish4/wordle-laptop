# Wordle (built on the word trie)

A Wordle game written in Rust. Guesses are checked against a **trie** (our own
data structure in the `trie` crate), and the game can be played either in the
terminal or in a window.

## Project layout

```
word-trie/
├── Cargo.toml          workspace file listing every crate
├── dictionary.txt      one word per line (only 5-letter A-Z words are used)
├── trie/               the trie data structure (insert, contains, delete, ...)
├── trie-cli/           a small terminal program for trying out the trie
├── wordle/             LIBRARY: the game rules, no printing or drawing
│   └── src/lib.rs      (also holds the unit tests)
├── wordle-cli/         terminal version of the game
│   └── src/main.rs
├── wordle-gui/         window version of the game (uses the macroquad crate)
│   └── src/main.rs
├── web/                the web page that runs the window version in a browser
│   ├── index.html
│   └── mq_js_bundle.js     macroquad's loader (copied from the macroquad crate)
└── .github/workflows/pages.yml   builds the web version and publishes it on GitHub Pages
```

## How to run

Run every command from the `word-trie/` folder, so `dictionary.txt` is found.

```
cargo run -p wordle-cli     # play in the terminal
cargo run -p wordle-gui     # play in a window
cargo test -p wordle        # run the tests of the game logic
cargo test --workspace      # run the tests of every crate
```

The first build of `wordle-gui` downloads `macroquad`, so it takes a minute.

## Play it in the browser (GitHub Pages)

The window version is also compiled to WebAssembly so it runs in a web page.
To publish it from your own GitHub repository:

1. Push this folder to a GitHub repository (branch `main`).
2. On GitHub open **Settings -> Pages**, and under **Source** choose **GitHub Actions**.
3. Push again (or open the **Actions** tab and run "Deploy Wordle to GitHub Pages").
4. After the workflow finishes, the game is at `https://<your-username>.github.io/<repository-name>/`.

To try the web build on your own computer you need the web target once:
`rustup target add wasm32-unknown-unknown`, then

```
cargo build -p wordle-gui --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/wordle-gui.wasm web/
cd web && python3 -m http.server 8000      # then open http://localhost:8000
```

(Delete `web/wordle-gui.wasm` afterwards; it is rebuilt by the workflow.)

## How to play

You have 6 guesses to find the secret 5-letter word. After each guess:

| Colour | Meaning                                   |
|--------|-------------------------------------------|
| Green  | right letter, right place                 |
| Yellow | letter is in the word, but in another place |
| Gray   | letter is not in the word                 |

* **Terminal:** type a word and press Enter.
* **Window / browser:** type letters, Backspace deletes, Enter submits. After
  the game ends, Enter starts a new one. The on-screen keyboard shows what you
  have learned about each letter (it is not clickable, so a keyboard is needed).

A guess that is not a real word (not in the trie) or does not have 5 letters is
refused and does **not** use up one of your 6 tries.

## How it works

* `wordle` (library)
  * `build_dictionary` / `load_dictionary` read the word file, put every valid
    5-letter word into the **trie**, and also into a list.
  * `pick_answer` turns a random number into a word of that list (a trie cannot
    give a random word, a list can). The random number comes from the program
    that calls it, which keeps the library free of the `rand` crate.
  * `Game::submit_guess` uses `trie.contains(...)` to check a guess is a real word.
  * `score_guess` colours a guess in two passes (greens first, then yellows),
    so repeated letters are handled correctly.
* `wordle-cli` and `wordle-gui` only handle input and output. They ask the
  library for the result and decide how to show it (emoji squares in the
  terminal, coloured tiles in the window).

## Tests

The tests are at the bottom of `wordle/src/lib.rs`. They cover scoring
(including repeated letters), loading the dictionary, refusing bad guesses,
winning, losing, and the keyboard colours.

## Dependencies

* `trie` (our own crate)
* `rand` 0.8 (terminal version only, for the random number)
* `macroquad` 0.4 (window and browser version only)
