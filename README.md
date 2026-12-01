# tallyrs

Counts lines, words, characters and bytes in files, like `wc`. Written in Rust, standard library only.

```
$ tallyrs notes.txt todo.txt
      3      15      75      76 notes.txt
     12      40     210     210 todo.txt
     15      55     285     286 total
```

## Build

```
cargo build --release
cargo test
```

## Status

Users on all three desktop platforms have asked for prebuilt binaries. There is no CI yet.
See the Issues tab for the 0.2.0 plan.
