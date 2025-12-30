use uuid::Uuid;

pub fn uuid_generator(seed: &str) -> String {
    Uuid::new_v5(&uuid::Uuid::NAMESPACE_DNS, seed.as_bytes()).to_string()
}