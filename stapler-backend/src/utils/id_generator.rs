use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum EntityType {
    User,
    Project,
    Idea,
}

pub fn generate_id(entity_type: EntityType, seed: &str) -> String {
    // Get current timestamp for randomness
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    
    // Combine entity type, name, and timestamp for uniqueness
    let input = format!("{}:{}:{}", 
        match entity_type {
            EntityType::User => "user",
            EntityType::Project => "project",
            EntityType::Idea => "idea",
        },
        seed,
        timestamp
    );
    // Hash the input
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let hash_bytes = hasher.finalize();
    
    // Convert to hex and take first 10 characters
    let hex_string = format!("{:x}", hash_bytes);
    
    // Add prefix based on entity type
    let prefix = match entity_type {
        EntityType::User => "u",
        EntityType::Project => "p",
        EntityType::Idea => "i",
    };
    
    format!("{}_{}", prefix, &hex_string[..16])
}