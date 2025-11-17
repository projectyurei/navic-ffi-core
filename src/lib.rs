use libc::{c_float, size_t};

unsafe extern "C" {
    fn process_data_preview(data: *const u8, data_len: size_t) -> c_float;
}

pub fn analyze_wallet_data(data: &[u8]) -> f32 {
    let len = data.len() as size_t;
    let score = unsafe { process_data_preview(data.as_ptr(), len) };
    score as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_mock_score() {
        let wallet = [0_u8; 4];
        let score = analyze_wallet_data(&wallet);
        assert!(score >= 0.0);
    }
}
