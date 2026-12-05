<p align="center"><img src="assets/icon.svg" width="140" alt="Tiselius logo"></p>

# Tiselius

An open-source, cross-platform GUI to control UV-Vis spectrophotometers

**Hardware support:**

* **NanoDrop ND-1000** microvolume UV-Vis spectrophotometer (Not affiliated with or endorsed by Thermo Fisher Scientific)


**Still being developed**

## Compatibility

| Model | Status |
|-------|--------|
| Ultra/UltraC/Ultra FL/UltraC FL | WIP |
| One/Oneᶜ | WIP |
| Eight | WIP |
| Lite Plus | WIP |
| 3300 | WIP |
| 2000/2000c | WIP |
| 8000 | WIP |
| 1000 | WIP |

## Screenshot

A single window: a measurement toolbar, an overlaid spectrum plot, and a table
of acquired samples. Select rows to overlay their spectra; export the plot and
table to PDF from the File menu. Feature requests are welcome (use github issues).

![Tiselius](docs/images/tiselius.png)

## Building & running

```sh
cargo run          # launch the GUI (mock backend)
cargo test         # run all tests
cargo clippy       # lint
```

### Using Tiselius as a library

Disable default features to depend on the measurement/device/format code
without pulling in Slint:

```toml
[dependencies]
tiselius = { version = "0.1", default-features = false }
```

```rust
use tiselius::measure::{calc, Spectrum};
use tiselius::formats::read_archive;
```

## License

MIT license

Note that the code has been generated using agentic AI. Thus, before using reusing parts, please check
if the code has been directly copied from somewhere else
