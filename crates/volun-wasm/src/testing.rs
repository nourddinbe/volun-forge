use volun_core::Seed;

pub(crate) const REFERENCE_SIZE: (u32, u32) = (9, 6);
pub(crate) const REFERENCE_SEED: Seed = Seed::new(42);

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) fn hex(walls: &[u8]) -> String {
    walls
        .iter()
        .filter_map(|walls| char::from_digit(u32::from(*walls), 16))
        .collect()
}
