use navic_ffi_core::analyze_wallet_data;

fn main() {
    let wallet_data = vec![0xDE, 0xAD, 0xBE, 0xEF, 0xAA, 0xBB, 0xCC, 0xDD];
    let score = analyze_wallet_data(&wallet_data);
    println!("Preview ML score: {:.2}", score);
}
