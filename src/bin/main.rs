#![no_std]
#![no_main]

use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
    rng::Rng,
};
use esp_println::println;
use heapless::Vec;
use sha2::{Digest, Sha256};

esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

fn hash(data: u8, nonce: u32) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data.to_be_bytes());
    hasher.update(&nonce.to_le_bytes());
    hasher.finalize().into()
}

// Verifica zeros no início
fn check_zeros(hash: &[u8; 32], zeros: usize) -> bool {
    hash[..zeros].iter().all(|&byte| byte == 0u8)
}

fn blink(led: &mut Output, delay: &mut Delay) {
    led.set_high();
    delay.delay_millis(200);
    led.set_low();
    delay.delay_millis(200);
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Configurar RNG nativo do ESP32 para gerar números aleatórios verdadeiros
    let mut rng = Rng::new(peripherals.RNG);

    let mut led: Output<'_> = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    let mut delay = Delay::new();

    println!("Kale Miner Start!");

    let mut nonce = 0;
    let mut entropy = 1; //(rng.random() & 0xFF) as u8;

    loop {
        let hash_result = hash(entropy, nonce);

        if nonce % 50000 == 0 {
            println!("Entropy: {} | Nonce {}", entropy, nonce);
        }

        if check_zeros(&hash_result, 2 as usize) {
            blink(&mut led, &mut delay);
            println!("NONCE: {} | HASH: {:?}", nonce, hash_result);
            nonce = 0;
            entropy = (rng.random() & 0xFF) as u8;
        }

        nonce += 1;
    }
}
