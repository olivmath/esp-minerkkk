#![no_std]
#![no_main]

use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};
use esp_println::println;
use sha2::{Digest, Sha256};

esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// Hash simples
fn hash(data: &str, nonce: u32) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data.as_bytes());
    hasher.update(&nonce.to_le_bytes());
    hasher.finalize().into()
}

// Verifica zeros no início
fn check_zeros(hash: &[u8; 32], zeros: usize) -> bool {
    for i in 0..(zeros / 8) {
        if hash[i] != 0 {
            return false;
        }
    }
    true
}

// Pisca LED
fn blink(led: &mut Output, delay: &mut Delay) {
    for _ in 0..3 {
        led.set_high();
        delay.delay_millis(200);
        led.set_low();
        delay.delay_millis(200);
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    
    let mut led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    let mut delay = Delay::new();
    
    println!("Kale Miner!");
    
    let mut nonce = 0;
    let mut block = 1;
    
    loop {
        println!("Bloco {}", block);
        
        // Minera
        loop {
            let hash_result = hash("Kale", nonce);
            if check_zeros(&hash_result, block) {
                println!("Minerado! Nonce: {}", nonce);
                break;
            }
            nonce += 1;
        }
        
        // Pisca LED
        blink(&mut led, &mut delay);
        
        block += 1;
        delay.delay_millis(1000);
    }
}
