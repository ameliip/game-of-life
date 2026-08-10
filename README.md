# Game of Life

[Conway's Game of Life](https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life), written in Rust. Board lives in a flat `Vec<Cell>`, rendered with [macroquad](https://github.com/not-fl3/macroquad).

## Demo

<p align="center">
  <img src="output.gif" alt="demo" width="480">
</p>

## Running it

```bash
cargo run --release
```

Board size and cell size are set as constants at the top of `main.rs` — bump `BOARD_WIDTH` for a bigger grid, adjust `CELL_SIZE` to keep the window a sane size.

## Notes

Built mostly as an exercise to get comfortable with Rust — ownership, iterators, and a `Display` impl.  

## License

[![WTFPL](https://www.wtfpl.net/wp-content/uploads/2012/12/wtfpl-badge-1.png)](http://www.wtfpl.net/about/)
