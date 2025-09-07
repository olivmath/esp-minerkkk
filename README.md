# Kale Project - IoT Miner System

> IoT mining system using ESP32 and Rust

## 📋 Prerequisites

Before starting, you need to have installed on your machine:

- **Rust** (version 1.86 or higher)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Git**
- **Python 3** (for some ESP-IDF tools)
- **Hardware**: ESP32 (any model)
- **USB Cable** to connect the ESP32 to the computer

## 🚀 Environment Setup

### 1. Install ESP32 Tools

```bash
# Install espup (main tool for Rust + ESP)
cargo install espup --git https://github.com/esp-rs/espup

# Configure toolchains and dependencies
espup install

# Install flash and debug tools
cargo install espflash
cargo install probe-rs-tools --locked
```

### 2. Configure Environment Variables

**IMPORTANT**: Run this command in **ALL** terminals before working with the project:

```bash
source ~/export-esp.sh
```

💡 **Tip**: Add this line to your `~/.zshrc` or `~/.bashrc` to automate:
```bash
echo 'source ~/export-esp.sh' >> ~/.zshrc
```

## 🏗️ Project Structure

```
kale-miner/
├── .cargo/
│   └── config.toml          # Cargo configurations for ESP32
├── src/
│   └── bin/
│       └── main.rs          # Main miner code
├── .gitignore               # Files ignored by Git
├── Cargo.toml               # Dependencies and configurations
├── Cargo.lock               # Dependency version lock
└── rust-toolchain.toml      # Specifies Rust toolchain
```

## 🔧 How to Use

### 1. Clone and Navigate

```bash
cd kale-miner
```

### 2. Compile the Project

```bash
# Compile (without flash)
cargo build

# Compile in release mode (optimized)
cargo build --release
```

### 3. Flash to ESP32

```bash
# Connect your ESP32 via USB and run:
cargo run

# Or using espflash directly:
espflash flash target/xtensa-esp32-none-elf/debug/kale-miner
```

### 4. Monitor Serial

```bash
# View ESP32 logs in real time
espflash monitor

# Or using probe-rs
cargo embed
```

## 🛠️ Development

### Enabled Features

- **SHA-256**: Cryptographic hash algorithm for mining
- **RNG**: ESP32 native random number generator
- **GPIO**: LED control for visual indication
- **no_std**: Bare metal environment (no standard library)
- **Hashcash**: Implemented proof-of-work algorithm

### Main Code Structure

```rust
#![no_std]
#![no_main]

use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
    rng::Rng,
};
use esp_println::println;
use sha2::{Digest, Sha256};

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    
    // Configure RNG and LED
    let mut rng = Rng::new(peripherals.RNG);
    let mut led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    
    // Main mining loop
    loop {
        // Hashcash algorithm here
    }
}
```

### Main Dependencies

The project uses the following dependencies in `Cargo.toml`:

```toml
[dependencies]
esp-bootloader-esp-idf = { version = "0.2.0", features = ["esp32"] }
esp-hal = { version = "=1.0.0-rc.0", features = ["esp32", "unstable"] }
esp-println = { version = "0.15.0", features = ["esp32"] }
sha2 = { version = "0.10", default-features = false }
heapless = { version = "0.8", default-features = false }
critical-section = "1.2.0"
```

### Mining Algorithm

The project implements a **hashcash** (proof-of-work) algorithm that:

1. **Generates entropy**: Uses ESP32's native RNG to generate random data
2. **Calculates hash**: Applies SHA-256 to data + nonce
3. **Verifies difficulty**: Searches for hashes that start with zeros
4. **Indicates success**: Blinks LED when finding a valid hash

```rust
fn hash(data: u8, nonce: u32) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data.to_be_bytes());
    hasher.update(&nonce.to_le_bytes());
    hasher.finalize().into()
}

fn check_zeros(hash: &[u8; 32], zeros: usize) -> bool {
    hash[..zeros].iter().all(|&byte| byte == 0u8)
}
```

## 🐛 Troubleshooting

### Error: "linker `xtensa-esp32-elf-gcc` not found"

**Solution**: Run `source ~/export-esp.sh` in the current terminal.

### Error: "Permission denied" when flashing

**Solution**: 
```bash
# Linux/macOS
sudo chmod 666 /dev/ttyUSB0  # or /dev/ttyACM0

# Or add your user to dialout group (Linux)
sudo usermod -a -G dialout $USER
```

### ESP32 not detected

1. Check if the USB cable supports data (not just power)
2. Press the BOOT button on ESP32 during flash
3. Check the serial port: `espflash board-info`

## 📚 Useful Resources

- [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/) - Official documentation
- [esp-hal Examples](https://github.com/esp-rs/esp-hal/tree/main/examples) - Practical examples
- [ESP32 Datasheet](https://www.espressif.com/sites/default/files/documentation/esp32_datasheet_en.pdf)
- [Rust Embedded Book](https://docs.rust-embedded.org/book/) - Rust embedded concepts

## 🎯 Project Roadmap

- [x] ✅ **Phase 1**: Configure Rust + ESP32 environment
- [x] ✅ **Phase 2**: Implement hashcash algorithm
- [ ] 📡 **Phase 3**: Wi-Fi integration and communication
- [ ] 🌐 **Phase 4**: Web interface and monitoring
- [ ] 🔗 **Phase 5**: Integration with Kale system

### Current Status

✨ **Functional miner implemented!** The ESP32 now runs:
- Proof-of-work algorithm (hashcash)
- Entropy generation with native RNG
- Search for hashes with configurable difficulty (2 leading zeros)
- Visual indication via LED when finding valid hash
- Detailed logs via serial port

## 🤝 Contributing

1. Fork the project
2. Create a branch for your feature (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 📄 License

This project is under the MIT license. See the `LICENSE` file for more details.

---

**Questions?** Open an issue or consult the official [esp-rs](https://github.com/esp-rs) documentation.
