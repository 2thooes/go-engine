use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use std::path::Path;
use std::fs;

/// Configuration struct for the Go engine
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub input_channels: usize, // Amount of input channels for the neural network
    pub conv_channels: usize, // Amount of convolutional channels for the neural network
    pub error_magic_number: u8, // Magic number used for error detection
    pub success_magic_number: u8, // Magic number used for success detection
    pub pass_magic_number: u8, // Magic number used for pass move
    pub top_k_value: usize, // Number of top moves to consider in move generation
    pub learning_rate: f64, // Learning rate for training the neural network
    pub debug: bool, // Just debug flag
    pub big_board_size: usize, // Size of the big board
    pub middle_board_size: usize, // Size of the middle board
    pub small_board_size: usize, // Size of the small board
}

// Default implementation for Config
impl Default for Config {
    fn default() -> Self {
        Self {
            input_channels: 14,
            conv_channels: 32,
            
            error_magic_number: 228,
            success_magic_number: 69,
            pass_magic_number: 99,
            
            top_k_value: 4,
            learning_rate: 1e-4,

            debug: false,

            big_board_size: 19,
            middle_board_size: 13,
            small_board_size: 9,
        }
    }
}

impl Config {
    /// Load from `config.toml`. Falls back to `Default` if the file is missing.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref();

        if !path.exists() {
            return Ok(Self::default());
        }

        let contents = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&contents)?;
        Ok(config)
    }
}

/// Global config - loaded once on first access
pub static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    Config::load("config.toml").expect("Failed to load config.toml")
});